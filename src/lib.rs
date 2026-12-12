use std::env;
use std::path::PathBuf;

use zed_extension_api::settings::LspSettings;
use zed_extension_api::{self as zed, Result};

struct FiveMRedMExtension;

fn game_folder(game: Option<&str>) -> Option<&'static str> {
    match game {
        Some(game) if game.eq_ignore_ascii_case("gtav") => Some("GTAV"),
        Some(game) if game.eq_ignore_ascii_case("rdr3") => Some("RDR3"),
        _ => None,
    }
}

fn slash_path(folder: PathBuf) -> String {
    folder.to_string_lossy().replace('\\', "/")
}

/// Zed's wasm process cwd is `extensions/work/<id>`, which only holds the build.
/// The vendored `plugin/` directory is in `extensions/installed/<id>`.
fn extension_dir_from_work(work: &std::path::Path) -> PathBuf {
    let installed = work.parent().and_then(|work_root| {
        if work_root.file_name().and_then(|name| name.to_str()) == Some("work") {
            let id = work.file_name()?;
            Some(work_root.parent()?.join("installed").join(id))
        } else {
            None
        }
    });
    installed.unwrap_or_else(|| work.to_path_buf())
}

fn lua_library(game: Option<&str>) -> Result<zed::serde_json::Value> {
    let plugin = extension_dir_from_work(&env::current_dir().map_err(|err| err.to_string())?)
        .join("plugin");
    let natives = plugin.join("library").join("natives");
    let mut library = vec![
        slash_path(plugin.join("library").join("runtime")),
        slash_path(natives.join("CFX-NATIVE")),
    ];
    if let Some(game) = game_folder(game) {
        library.push(slash_path(natives.join(game)));
    }

    Ok(zed::serde_json::json!({
        "Lua": {
            "runtime": {
                "version": "Lua 5.4",
                "nonstandardSymbol": [
                    "/**/", "`", "+=", "-=", "*=", "/=", "<<=", ">>=", "&=", "|=", "^="
                ]
            },
            "workspace": {
                "library": library,
                "ignoreDir": [".vscode", ".git", ".github", "node_modules", "\\[cfx\\]"]
            }
        }
    }))
}

impl zed::Extension for FiveMRedMExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        _language_server_id: &zed::LanguageServerId,
        _worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        // Zed starts a server listed for Lua even when it is opt-in. This id is
        // not attached to Lua, but refuse a launch if it is started anyway.
        Err("FiveM RedM only adds natives to lua-language-server".into())
    }

    fn language_server_additional_workspace_configuration(
        &mut self,
        _language_server_id: &zed::LanguageServerId,
        target_language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<zed::serde_json::Value>> {
        if target_language_server_id.as_ref() != "lua-language-server" {
            return Ok(None);
        }

        let game = LspSettings::for_worktree("fivem-redm", worktree)
            .ok()
            .and_then(|settings| settings.settings)
            .and_then(|settings| {
                settings
                    .get("game")
                    .and_then(|value| value.as_str())
                    .map(str::to_owned)
            });

        Ok(Some(lua_library(game.as_deref())?))
    }
}

zed::register_extension!(FiveMRedMExtension);

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{extension_dir_from_work, game_folder};

    #[test]
    fn game_defaults_to_cfx_native() {
        assert_eq!(game_folder(None), None);
        assert_eq!(game_folder(Some("nope")), None);
        assert_eq!(game_folder(Some("gtav")), Some("GTAV"));
        assert_eq!(game_folder(Some("RDR3")), Some("RDR3"));
    }

    #[test]
    fn library_path_uses_the_installed_extension_dir() {
        let extensions = Path::new("Zed").join("extensions");
        let work = extensions.join("work").join("fivem-redm-native-snippets");
        let installed = extension_dir_from_work(&work);
        assert_eq!(
            installed,
            extensions.join("installed").join("fivem-redm-native-snippets")
        );
    }

    #[test]
    fn snippets_are_well_formed_and_documented() {
        let snippets: zed_extension_api::serde_json::Value =
            zed_extension_api::serde_json::from_str(include_str!("../snippets/lua.json"))
                .expect("snippets/lua.json is not valid JSON");
        let readme = include_str!("../README.MD");
        let mut prefixes = std::collections::HashSet::new();

        for (name, snippet) in snippets.as_object().expect("top level must be an object") {
            let prefix = snippet["prefix"].as_str().unwrap_or_else(|| panic!("{name}: no prefix"));
            assert!(prefixes.insert(prefix), "{name}: duplicate prefix {prefix}");
            assert!(
                snippet["description"].as_str().is_some_and(|d| !d.is_empty()),
                "{name}: no description"
            );
            assert!(readme.contains(&format!("| `{prefix}` |")), "{name}: missing from README");

            let lines = snippet["body"].as_array().unwrap_or_else(|| panic!("{name}: no body"));
            assert!(!lines.is_empty(), "{name}: empty body");
            let body: String = lines
                .iter()
                .map(|line| line.as_str().unwrap_or_else(|| panic!("{name}: non-string line")))
                .collect::<Vec<_>>()
                .join("\n");
            assert!(body.matches("$0").count() <= 1, "{name}: more than one $0");

            let stops = tab_stops(&body).unwrap_or_else(|err| panic!("{name}: {err}"));
            let highest = stops.iter().copied().max().unwrap_or(0);
            for stop in 1..=highest {
                assert!(stops.contains(&stop), "{name}: tab stop ${stop} is skipped");
            }
        }
    }

    fn tab_stops(body: &str) -> Result<Vec<u32>, String> {
        let mut stops = Vec::new();
        let mut rest = body;
        while let Some(at) = rest.find('$') {
            rest = &rest[at + 1..];
            let (digits, braced) = match rest.strip_prefix('{') {
                Some(inner) => {
                    let end = inner.find('}').ok_or("unclosed ${")?;
                    let placeholder = &inner[..end];
                    let digits = placeholder.split(':').next().unwrap_or_default();
                    (digits, true)
                }
                None => (&rest[..rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len())], false),
            };
            let stop: u32 = digits
                .parse()
                .map_err(|_| format!("bad tab stop near ${}", &rest[..rest.len().min(12)]))?;
            stops.push(stop);
            if braced {
                rest = &rest[rest.find('}').unwrap() + 1..];
            }
        }
        Ok(stops)
    }
}
