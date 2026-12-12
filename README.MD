# FiveM RedM Snippets for Zed

Write FiveM and RedM resources in [Zed](https://zed.dev) with completion for CitizenFX natives and short snippets for the code you type in every resource: threads, events, commands, NUI callbacks and `fxmanifest.lua`.

Type `RegisterNetEvent`, press Tab, and you get the full handler with the cursor on the event name. Type `GetEntityCoords(` and Lua Language Server shows the parameters, because it knows the CitizenFX definitions.

This project is not made or endorsed by Cfx.re. The definitions in `plugin/` come from [overextended/fivem-lls-addon](https://github.com/overextended/fivem-lls-addon) (MIT).

## What you get

- **Snippets** for the boilerplate of a FiveM or RedM resource, with tab stops on the parts you change.
- **Native completion** for CFX natives by default, plus GTA V or RDR3 natives when you choose a game.
- **Fewer false warnings** from Lua Language Server, which no longer calls `CreateThread` or `TriggerServerEvent` an undefined global.
- **Nothing runs in your game.** The definitions only tell the editor the names; your server calls the real functions.

## Requirements

- [Zed](https://zed.dev)
- Zed's **Lua** extension, so `.lua` files use the Lua language and `lua-language-server` is available

## Install

The extension is not in Zed's extension list yet. Clone this repository:

```powershell
git clone https://github.com/PHUMWIWAT/zed-fivem-redm-snippets.git
```

In Zed, open the command palette, run `zed: install dev extension`, choose the cloned folder, then reopen Zed.

## Snippets

Open a `.lua` file and type a prefix. The snippet appears in the completion list.

| Prefix | Inserts |
| --- | --- |
| `CreateThread` | `CreateThread` loop with `Wait` |
| `Citizen.CreateThread` | The same loop as `Citizen.*` |
| `RegisterNetEvent` | A net event registration |
| `AddEventHandler` | An event handler |
| `RegisterCommand` | A command |
| `TriggerServerEvent` | A server event |
| `TriggerClientEvent` | A client event |
| `TriggerEvent` | A local event |
| `RegisterNUICallback` | An NUI callback |
| `PerformHttpRequest` | An HTTP request |
| `fxmanifest` | An `fxmanifest.lua` header for GTA V |
| `fxmanifest-rdr3` | An `fxmanifest.lua` header for RedM |
| `client_script` | A client script line |
| `server_script` | A server script line |
| `shared_script` | A shared script line |
| `vector3` | `vector3(x, y, z)` |
| `PlayerPedId` | The local ped and its coords |
| `vector4` | `vector4(x, y, z, w)` |
| `SetTimeout` | A function run once after a delay |
| `onResourceStart` | A start handler for this resource only |
| `onResourceStop` | A stop handler for this resource only |
| `playerDropped` | A server handler for a player leaving |
| `RegisterKeyMapping` | A command bound to a rebindable key |
| `RequestModel` | Load a model, wait for it, then release it |
| `AddStateBagChangeHandler` | A state bag change handler |
| `SendNUIMessage` | A message to the NUI page |
| `SetNuiFocus` | NUI keyboard and mouse focus |
| `exports` | A resource export |

For example, `CreateThread` inserts:

```lua
CreateThread(function()
	while true do
		Wait(0)

	end
end)
```

To add your own, edit `snippets/lua.json`, then install the dev extension again. `cargo test` checks that the file parses, every prefix is unique and listed in this table, and every body is well formed.

## Natives

By default the extension loads `plugin/library/runtime` and `plugin/library/natives/CFX-NATIVE`. It does not run `plugin/plugin.lua`.

To add game natives, set `game` in your Zed settings:

```json
{
  "lsp": {
    "fivem-redm": {
      "settings": {
        "game": "gtav"
      }
    }
  }
}
```

| `game` | Adds |
| --- | --- |
| `gtav` | `plugin/library/natives/GTAV` |
| `rdr3` | `plugin/library/natives/RDR3` |
| anything else | nothing, only the defaults |

After you install the extension or change `game`, install the dev extension again, reopen Zed, and run `editor: restart language server`.

## Contributing

Found a missing snippet or a wrong definition? Open an issue or a pull request. Snippets live in `snippets/lua.json`; the native definitions come from the upstream addon, so fixes to them belong there.

## License

See [LICENSE](LICENSE). The files in `plugin/` keep their own MIT license from overextended/fivem-lls-addon.
