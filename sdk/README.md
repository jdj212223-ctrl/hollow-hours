# Hollow Hours SDK

Make mods for Hollow Hours, or your own version of the whole game, in the editor you already use.

## What's in it

| | |
|---|---|
| `hh-sdk` | The command-line tool. It comes with the game: next to `hollow-hours` on Windows and Linux, inside `Hollow Hours.app/Contents/MacOS/` on a Mac. |
| `schema/` | JSON Schemas for `hh.json` and `content.json`: every rule with its range, colours, characters, 30 x 18 maps, doors. |
| `python/hollowhours.pyi` | Type hints for mod scripts (`script.py`). |
| `hollow-hours-sdk.vsix` | The VS Code extension. |
| `examples/` | The official mods (Fast Infected, Kind Radio, Night Mall) to learn from. |

## hh-sdk

```
hh-sdk new <name> [--map | --script]   a new mod folder (rules by default)
hh-sdk check [folder]                  check it exactly the way the game will
hh-sdk play [folder]                   install it into your game and start the game (then choose INFECTION)
hh-sdk pack [folder]                   make <name>.hh to upload on the website or share
hh-sdk ide [folder]                    write the IDE files again
hh-sdk fork                            how to make your own version of the game
```

## Your IDE

Every mod `hh-sdk new` makes is ready to open:

- **IntelliJ IDEA** (and PyCharm, WebStorm, Rider...): open the folder. `.idea/` maps the schemas (autocomplete and red squiggles in `hh.json` / `content.json`) and adds run configurations **Hollow Hours: check / play / pack** to the toolbar. Scripts get `hollowhours.pyi`.
- **Visual Studio**: open the folder. Each JSON file starts with a `"$schema"` line, which Visual Studio follows for autocomplete and checking.
- **VS Code**: open the folder. `.vscode/` maps the schemas and adds tasks (Terminal > Run Task, or Ctrl/Cmd+Shift+B to play). Install `hollow-hours-sdk.vsix` (Extensions > ... > Install from VSIX) for snippets (`hh-map`, `hh-character`, `hh-rules`) and the **Hollow Hours:** commands.
- **Anything else** (Zed, Sublime, Neovim, Xcode...): the `"$schema"` line works in any editor with JSON Schema support; `hh-sdk` works in any terminal.

## Mods, briefly

- `hh.json`: name, version, description.
- `content.json`: `rules`, `characters` (up to 12), `maps` (up to 8; 30 x 18 tiles: `#` wall, `.` floor, `,` grass, `~` water, `b` bed, `L` lamp, `d` drawer, `A`-`Z` doors), `start`, `text`, `theme`, `remove`, `intro`.
- `script.py` (optional): `on_start`, `on_tick`, `on_night`, `on_over` return actions (`say`, `log`, `give`, `credits`, `fear`, `item`). Scripts run sandboxed: no files, no network, no other programs.

## Your own version of the game

`hh-sdk fork` prints the steps: fork the repository, change what you like, push, and your fork's GitHub Actions build and release every platform. Players choose your version in Settings > Updates > Update source.
