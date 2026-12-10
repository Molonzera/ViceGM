# ViceGM

**ViceGM** is a fork of [VIctory](https://github.com/Marvisak/VIctory), the Xbox Series runtime by Marvisak and
contributors, aimed at older graphics cards, first of all the **AMD Radeon RX 580 8 GB**. It builds on Simo's fork of
VIctory and on bymsec's RX 580 work (the Old Wolf package), and brings over the game's own graphics settings menu from
[LarpCity](https://github.com/larpcity/larp).

The goal: **20 to 25 fps without frame generation on an RX 580**, from the game's own graphics settings chosen in a
menu like Red Dead Redemption 2's.

> [!WARNING]
> **Experimental.** Tested on one RX 580 PC. Expect low fps, slow first minutes, missing textures and possible GPU
> freezes. **Save your work before you play.**

> [!IMPORTANT]
> **No game files are included and none ever will be.** You need your own legally owned copy of the game.

All the people and projects ViceGM is built from are listed in **[CREDITS.md](CREDITS.md)**.

## What ViceGM adds

| | |
|---|---|
| **Native graphics settings** | About 90 of the game's own graphics settings (shadows, lighting, water, vegetation, texture distances, ...) changed while the game runs. The way in, the settings table and its addresses are LarpCity's (`crates/victory-hle/src/native_gfx.rs`): our values go into the game's settings block when it applies it, and a change goes through the game's own settings manager, as a change in its pause menu does. |
| **New mod menu look** | "Neon Vice City": night purple, hot pink and cyan, a sunset behind the header. |
| **Graphics pages** | Screen, Quality, Shadows, Textures, Water & fog, in RDR2's order. Each row shows the game's own value until you change it, and says when a change takes effect (at once, after a short pause while the picture is rebuilt, or at the next start) and whether it is untested on an RX 580. "Graphics: game defaults" on the Tools page puts them all back. |
| **Long pages scroll** | with the selection. |
| **Name** | The game window shows "ViceGM" before the launcher's title. |

Everything VIctory, Simo's fork and Old Wolf already had (pass skip groups, detail values, frame generation, the
shader and timing pages, saves and settings codes) is still there.

## Use it

ViceGM runs through the **Old Wolf** launcher for now (its guide: [docs/OLD_WOLF_GUIDE.md](docs/OLD_WOLF_GUIDE.md)).
Build ViceGM, then in the Old Wolf folder keep a copy of the old files and replace:

| ViceGM build | Old Wolf folder |
|---|---|
| `target/release/victory.exe` | `simo/victory.exe` |
| `rx580/modmenu/bin/Release/net8.0-windows/` `modmenu.exe`, `modmenu.dll`, `modmenu.deps.json`, `modmenu.runtimeconfig.json`, `gfx_options.txt` | `modmenu/` |

The program keeps the name `victory.exe` and the `VICTORY_*` switches, so the launcher and the mod menu still find
it. In the game, Numpad 0 (or F8 / Insert) opens the menu; the graphics pages are the first ones.

## Build

Windows 10/11 x64 with:

- Rust (the version in [rust-toolchain.toml](rust-toolchain.toml); `rustup` installs it on the first build)
- Visual Studio 2022 Build Tools with the C++ workload and a Windows SDK
- .NET 8 SDK (for the mod menu)

```powershell
cargo build --release -p victory
dotnet build rx580/modmenu -c Release
```

The menu's option list `rx580/modmenu/gfx_options.txt` is made from the Rust table:

```powershell
$env:VICEGM_CATALOG_OUT = "rx580/modmenu/gfx_options.txt"
cargo test -p victory-hle --lib write_menu_catalog -- --ignored
```

`modmenu.exe --preview out.png --page 2 --lang pt` draws the menu with sample values, without the game.

## For developers

- Technical notes, measurements and the `VICTORY_*` switches: [rx580/NOTES.md](rx580/NOTES.md)
- Native graphics: lines `@gfx.<key>=<value>` in the file `VICTORY_SKIP_FILE` names (the menu writes them;
  `default` gives the game's value back). `victory.exe` writes `vicegm_gfx.txt` beside that file with every option
  and the game's own values. `VICTORY_NATIVE_GFX=0` turns it off.
- Linux (Proton): community guide [LINUX_GUIDE.md](LINUX_GUIDE.md), not tested.

## Em português

O **ViceGM** é um fork do VIctory para placas de vídeo antigas, começando pela **RX 580 8 GB**. A meta é 20 a 25 fps
sem geração de quadros, usando as configurações gráficas do próprio jogo num menu como o do Red Dead Redemption 2
(páginas Tela, Qualidade, Sombras, Texturas, Água e névoa), com o visual "Neon Vice City". Nenhum arquivo do jogo vem
junto: você precisa da sua própria cópia. Por enquanto ele roda pelo launcher Old Wolf (veja "Use it" acima). Os
créditos de todos os projetos e pessoas de que ele é feito estão em [CREDITS.md](CREDITS.md).

## License

**GPL-3.0-or-later**, as VIctory, Simo's fork, Old Wolf and LarpCity are. See [LICENSE](LICENSE). Code taken from
other GPL forks keeps its credit in the code comments and in [CREDITS.md](CREDITS.md).
