# deskneko

A cat that walks around your **Windows desktop** — it chases the mouse, sleeps, scratches itself and switches skins. Native Rust: ~10 MB of RAM, no webview, no Electron.

![32x32 layered window with per-pixel alpha, always on top](docs/deskneko.png)

Six skins embedded in the executable (spritesheet 256×128, 8×4 grid of 32×32 cells).

## Download

Prebuilt for Windows — no toolchain needed:

- [`deskneko.exe`](https://github.com/devilzcore/deskneko/releases/latest/download/deskneko.exe) — portable single file (~260 KB), just run it
- [`deskneko-windows-x64.zip`](https://github.com/devilzcore/deskneko/releases/latest/download/deskneko-windows-x64.zip) — the exe plus README, LICENSE and THIRD_PARTY_NOTICES
- [`deskneko-sprites.zip`](https://github.com/devilzcore/deskneko/releases/latest/download/deskneko-sprites.zip) — the six spritesheets (public domain), for educational and personal projects

The source is available through **Code → Download ZIP** or `git clone`.

## Run

```powershell
cd deskneko
cargo run --release
```

The final executable lands in `target\release\deskneko.exe` (~240 KB, sprites embedded). You can copy it anywhere — no asset folder needed.

## Usage

| Action | How |
|---|---|
| Chase the mouse | automatic |
| Mouse passes through the cat | **default**; `Win+Alt+C` or the tray menu toggles it |
| Drag the cat | left-button drag (only with click-through off) |
| Sleep / wake up | `Win+Alt+Z`, double-click the cat (only without click-through) or the tray menu |
| Change skin | `Win+Alt+X` or the tray menu |
| Change language | tray menu › Language, or `--lang` |
| Open the menu | **only** through the tray icon (right-click or double-click) |
| Quit | `Win+Alt+Q` or the tray menu |

Right-clicking the cat does not open a menu — the tray icon is the only menu surface. With click-through on (the default) the cat is purely decorative: the mouse goes straight through it. Use `--no-click-through` or uncheck the option in the menu to drag it and double-click it.

The hotkeys are **global** (`RegisterHotKey`), so they work with any window focused — unlike the web version, which only reacts when the page has focus.

> **Why not `Shift+letter`?** `RegisterHotKey` consumes the combination: while the cat was running, typing a capital `Q` in any app wrote nothing **and** quit the cat. `Win+Alt+letter` does not exist in normal typing, so it never gets in the keyboard's way. If you want the old scheme, use `--hotkeys shift`; to turn hotkeys off, `--hotkeys off` (the tray keeps working).

The tray icon is the active skin's own `idle` sprite; on Windows 11 it may land in the *overflow* (the arrow next to the clock), like any new icon.

### Options

```text
-s, --skin <id>        classic | dog | tora | maia | vaporwave | pink
    --speed <px>       pixels per tick (default 10)
    --interval <ms>    tick interval (default 100)
    --scale <factor>   cat size (fixes the scale; default: monitor DPI)
    --click-through    the mouse passes through the cat (default)
    --no-click-through the cat can be dragged and clicked again
    --hotkeys <mode>   win-alt (default) | shift | off
    --lang <code>      en (default) | pt-br | es
    --autostart        register the app to start with Windows
    --remove-autostart
-h, --help             show the help in the selected language
```

### State and languages

The chosen options (skin, click-through and language) live in **`deskneko.ini`, next to the `.exe`** — in whatever folder you put the executable. Nothing is written to `%APPDATA%`.

```ini
skin=classic
click_through=1
lang=en
```

Any option passed on the command line (`--skin dog`, `--lang pt-br`, `--no-click-through`) is applied and becomes persisted state. The default language is **English**; Portuguese (Brazil) and Spanish are also available, both through the CLI (`--lang`) and through the tray submenu, which switches the interface on the fly. `--help` follows the selected language.

`--autostart` is the **only** option that writes to the registry (`HKCU\...\CurrentVersion\Run`), and only when requested.

## How it works

```
src/
  main.rs        entry point, CLI, console borrowed from the parent terminal
  app.rs         cat state machine (pure, testable, no Win32)
  sprites.rs     GIF decoding, cells, premultiply + scaling
  pet_window.rs  layered window, DIB, timers, hook, tray, hotkeys, dragging
  config.rs      arguments + persisted state next to the .exe
  i18n.rs        English, Portuguese (Brazil) and Spanish strings
  autostart.rs   Run registry entry
```

The loop is simple: a 100 ms `WM_TIMER` moves the cat 10 px toward the last known cursor position, picks the spritesheet cell from the direction (±0.5 thresholds on the normalized vector) and stops 48 px from the mouse to enter `idle()`. Three event sources feed that state machine:

- `WM_TIMER` — the 100 ms cadence;
- `WH_MOUSE_LL` — a global mouse hook keeps the cursor position always current and, when the cat is stopped next to the mouse, fires a `WM_WAKE` so it reacts **on the first movement** instead of waiting for the next tick (the alert pose shows up in ~15 ms, measured by pixel diff);
- `WM_DPICHANGED` — when entering a monitor with a different scale, recreates the DIB and rescales sprite and speed.

Design notes compared to a browser implementation:

| Browser | Here |
|---|---|
| `<div>` + `background-position` | `WS_EX_LAYERED` window + `UpdateLayeredWindow` |
| DOM `mousemove` | `WH_MOUSE_LL` hook (fallback: `GetCursorPos` per tick) |
| `z-index: 9999` | `HWND_TOPMOST` |
| hotkey only while the page has focus | global `Win+Alt+Z` hotkey + tray menu |
| art in CSS px | automatic DPI scaling, including when switching monitors |

### Details that matter

- **Premultiplied alpha.** `UpdateLayeredWindow` with `AC_SRC_ALPHA` requires premultiplied BGRA; `blit` converts before copying to the DIB (otherwise the edges get a halo).
- **Per-monitor DPI.** `SetProcessDpiAwarenessContext(PER_MONITOR_AWARE_V2)`; the initial scale comes from `GetDpiForWindow` (not `GetDpiForSystem`, which only reflects the primary monitor) and is redone on every `WM_DPICHANGED`. The cat is 32×scale px and the speed scales too, keeping the same feel as the web version. `--scale` fixes the size and ignores those changes.
- **Hook with fallback.** If the system refuses the `WH_MOUSE_LL`, the cat keeps working through `GetCursorPos` on every tick — it only loses the immediate reaction.
- **Multi-monitor.** The usable area comes from `SM_X/Y/CXVIRTUALSCREEN` (coordinates can be negative), not `innerWidth`.
- **No focus stealing.** `WS_EX_NOACTIVATE` + `WS_EX_TOOLWINDOW`: it does not show up in Alt+Tab and clicking the cat does not take focus away from what you are doing.
- **Z-order watchdog.** A 2 s timer checks whether the cat is still in the topmost band: if the `WS_EX_TOPMOST` style is gone or a normal window is stuck on top of the sprite, it reapplies `SetWindowPos(HWND_TOPMOST)`. Other windows that are genuinely topmost (Task Manager, menus, tooltips) and owned popups are left alone — that is why the cat does not fight them.
- **Real Win32 menu** (`TrackPopupMenu`), with `SetForegroundWindow` beforehand so it closes when you click outside. The menu now lives only in the tray icon — right-clicking the cat is ignored on purpose.
- **Languages.** Every visible string comes from `i18n.rs` (`Msg::text(lang)`); the tray submenu switches the language at runtime, saves it to the `.ini` and updates the tooltip. Skin names are proper nouns and do not change.

## Tests

```powershell
cargo test
```

25 tests cover the state machine (speed per tick, stopping at 48 px, screen clamping, sleep, dragging, all 8 directions), the sprite pipeline (every skin decodes, every cell fits the grid, output is premultiplied BGRA and never exceeds the alpha channel, RGBA cell for the tray icon), the CLI (defaults, flags, `--hotkeys`, `--lang`) and the persisted state (click-through on by default, `.ini` round trip, compatibility with the old `.ini`, state next to the `.exe`).

Live verification used screenshots and `SendInput`: mouse reaction in 16–23 ms, sprite 40→48→32→64 px when switching DPI 120→144→96→192, tray icon, global hotkeys (`Win+Alt+X` changes the skin, `Win+Alt+Q` quits, `Shift+Q` is ignored), `deskneko.ini` created next to the `.exe` (and nothing in `%APPDATA%`), `WS_EX_TRANSPARENT` present by default, right-click on the cat opening no menu (with and without click-through) and the tray menu in English, Portuguese and Spanish.

## Known limitations

- **Exclusive fullscreen** games sit above any topmost window — the cat disappears in them. Borderless/windowed works.
- Windows that are also **always-on-top** (pinned Task Manager, floating player) stay above the cat, like any topmost — the watchdog does not fight them. If Windows demotes the cat to the normal band, it returns to the top within 2 s.
- Reacting to the first movement depends on the hook; if another app installs a hook that stalls (or the system refuses), the reaction falls back to the 100 ms step.
- Windows 11 may hide new icons in the tray overflow; drag it to the visible area if you want to pin it.
- Global hotkeys are registered per process: if another app already owns the combination (e.g. Game Bar on `Win+Alt+R`), `RegisterHotKey` fails and the warning goes to the console — the tray menu keeps working.
- `deskneko.ini` lives in the `.exe` folder; if it is read-only (e.g. `Program Files` without elevation), options are not saved and a warning appears in the console.
- Windows only (uses `windows-sys`).

## License

MIT — see [LICENSE](LICENSE). The cat sprites are public-domain art from the original `oneko`; see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
