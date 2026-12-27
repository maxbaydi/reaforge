# ReaForge

**A visual theme editor for REAPER.** Click any part of the REAPER window and change it: color, shape, size,
icon, place. No WALTER code, no `rtconfig.txt`, no image editor.

[Русская версия](README.ru.md) · [Download](https://github.com/maxbaydi/reaforge/releases/latest) · [Step-by-step guide](docs/tutorial.md) · Free, GPL-3.0 · Windows 10/11

![A theme in 20 seconds: palettes, round buttons, right-click menu, dragging a button, and REAPER with the result](docs/media/tour-en.gif)

## Watch: your own theme in two minutes

[![Video: your own REAPER theme in two minutes](docs/media/tutorial-en.png)](https://cdn.jsdelivr.net/gh/maxbaydi/reaforge@main/docs/media/tutorial-en.mp4)

The same lesson with an animation for every step: **[docs/tutorial.md](docs/tutorial.md)**.

## What it does

- **The whole REAPER window on one canvas.** Toolbar, tracks, clips, envelopes, transport, mixer, MIDI editor.
  Every change shows everywhere at once.
- **Click to edit, right-click for quick settings.** Colors, corner radius, relief, shadow, icon.
- **Colors in one click.** Ready palettes, or a palette picked from a screenshot of any program.
- **Ready looks** for buttons, knobs, faders, meters and clips, with sliders to tune them.
- **Your own graphics.** Put an SVG or PNG on any button, or replace the whole icon set. Lucide, Tabler,
  Phosphor and Material Symbols are a click away, and there is a search in the Iconify catalogue.
- **Your own layout.** Drag parts, pull handles, group them into rows, hide what does not fit when the panel
  gets narrow.
- **A reference over the canvas.** Keep a screenshot of the look you are after next to your theme, or lay it
  on top, and pick colors from it.
- **REAPER's own view settings**, such as the grid under the items or the transport position, are chosen on
  the canvas too and switched on together with the theme.
- **One button to REAPER.** *Apply in REAPER* turns the theme on without a restart, *Restore* brings the
  previous one back. *Export…* makes a single `.ReaperThemeZip` to share. 100, 150 and 200 % scaling is built in.

## Made with ReaForge

Themes that come with the program, in REAPER itself. Take one as a base and change it.

| Studio | Cube |
|---|---|
| ![REAPER with the Studio theme: strips in track colors, flat faders](docs/media/reaper-studio.png) | ![REAPER with the Cube theme: grey panels, letters on the buttons, number blocks in track colors](docs/media/reaper-cube.png) |

The theme from the video:

![REAPER with the Midnight theme: dark blue panels, round buttons, rounded clips](docs/media/reaper-midnight.png)

## Install

You need Windows 10 or 11 (64-bit) and REAPER 7. Tested with REAPER 7.84.

1. Download **`ReaForge-…-setup.exe`** from the [latest release](https://github.com/maxbaydi/reaforge/releases/latest)
   and run it. No administrator rights needed. There is also a `.zip`: unpack it and start `reaforge.exe`.
2. The installer is not code-signed, so Windows SmartScreen may warn: *More info → Run anyway*.
3. If Windows 10 says that WebView2 is missing, agree to open the Microsoft download page. Windows 11 has it already.

The language of the window follows your system; the *RU* / *EN* button at the top right switches it.

macOS: the code is written with it in mind, but nobody has built or tried it there yet. Reports are welcome.

## Good to know

- ReaForge makes **its own themes**. It does not open other people's themes for editing, though it can take
  the picture of a single button from a theme installed in your REAPER.
- Preferences, the action list and the FX browser are drawn by REAPER: a theme changes only their colors.
- View settings of REAPER itself do not travel inside a `.ReaperThemeZip`. Whoever gets your theme sets them by hand.
- ReaForge never overwrites a theme it did not create.
- Icons taken from other people's themes or screenshots belong to their authors. Share such a theme only if you may.

## Something is wrong?

| What you see | What to do |
|---|---|
| “REAPER is not running” or no answer | Open REAPER, close any question it is asking, press the button again |
| *Apply* and *Export…* are greyed out | The reason is written in the window; Ctrl+Z usually helps |
| A theme with this name already exists | Rename yours in the top line |
| The icon catalogue is unavailable | Check the internet connection: icons are downloaded on request |

Anything else: [open an issue](https://github.com/maxbaydi/reaforge/issues). Tell your Windows and REAPER versions
and attach the project file `.reaforge.json` if you can.

## Build from source

[Rust](https://rustup.rs) 1.93 or newer.

```sh
cargo run -p editor                                    # the editor
cargo test --workspace                                 # tests
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p release                                   # installer and archive in dist, needs Inno Setup 6
cd apps/editor/e2e && npm install && npm test          # window scenarios, Windows only
```

Developer documentation, one page per feature, is in [docs](docs/README.md) (in Russian).

## License and credits

[GPL-3.0-or-later](LICENSE).

The WALTER evaluator and the reader of image guide lines are based on
[FastTrackStudio](https://github.com/FastTrackStudios/FastTrackStudio) (GPL-3.0, commit `7453654f`).

ReaForge is an independent project. REAPER is a trademark of Cockos Incorporated, Studio One of PreSonus,
Fender Studio of Fender, Cubase of Steinberg. None of them made or endorsed it. The bundled themes are drawn
from scratch and contain no graphics from those programs.
