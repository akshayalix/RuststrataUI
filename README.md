# RuststrataUI

A native GUI front-end for the `rust.exe` (rustingstrata) inference engine CLI,
built with [egui/eframe](https://github.com/emilk/egui).

![RuststrataUI v0.9.0 — Run tab with the orange accent selected](assets/screenshots/rust-interface.png)

- **Target CLI:** `rust.exe` — rustingstrata **1.9.8** (Windows x86_64)
- **GUI version:** see `Cargo.toml` / `CHANGELOG.md` (SemVer + git tags)
- **Build toolchain:** Rust **1.95+** (edition 2024; required by `sysinfo` 0.40 and `eframe` 0.38)

## Features

- **Run tab** — the CLI's argument surface as a form, generated from a declarative
  spec (`src/cli_spec.rs`, transcribed from `rust.exe serve --help` of v1.9.8):
  - booleans as toggle buttons, values as input fields, enums as dropdowns
  - file arguments (`--model`, `--ple`, `--mmproj`, `--mtp-model`, …) with
    native **Browse** buttons (GGUF filter)
  - options grouped in collapsible sections; live **command preview** of the
    exact argv that will be launched
- **Single instance** — a second launch exits immediately and brings the
  running window to the front (restoring it from minimized or the system tray),
  or shows an "already running" notice if no window is found
- **Log tab** — in-app log of the engine's stdout/stderr (ANSI stripped,
  color-coded, autoscroll toggle, line count and Clear button)
- **Dashboard tab** — tokens/s cards with a sparkline, CPU %, system RAM,
  GPU VRAM (via `sysinfo`), context length, engine-reported VRAM/RAM hints
  scraped from its logs, and raw `/metrics` + `/v1/vram` responses when running
  `serve`
- **Settings tab** - engine path (default: `rust.exe` next to the GUI exe),
  version check, **close-to-system-tray toggle** (`tray-icon`, using
  `assets/rust.png` as the tray icon; tray menu has Show / Quit), preset
  save/load in the engine's own `--preset` (`name = value`) format, and
  automatic persistence of the window size and **position across monitors**
  (falls back to a visible monitor if the saved display was disconnected)
- Stop kills the **whole process tree** on Windows (`taskkill /T`), so
  `rpc-worker` children don't leak

## Building

In your build sandbox, from this directory:

```sh
cargo build --release
```

**Engine discovery:** with an empty Settings path, the GUI looks next to
`ruststrata-ui.exe` for `rust.exe` first, then falls back to the released
engine filename `rustingstrata-windows-x86_64.exe` — so a freshly downloaded
engine works without renaming (renaming it to `rust.exe` is optional). To use
any other filename or location, point **Settings → Engine (rust.exe) → Path**
at the file. Nothing is pre-built or pre-installed in this repository.

## Layout

```
src/
  main.rs        entry point, window options
  app.rs         App state, tabs, event polling, dashboard rendering
  cli_spec.rs    declarative argument spec for `chat`/`serve` + argv builder + presets
  runner.rs      engine process spawn, log capture, stdin pipe, tree-kill
  telemetry.rs   ANSI stripping, speed-log parsers, serve endpoint polling
  sysstats.rs    background CPU/RAM/VRAM sampler (sysinfo)
  settings.rs    %APPDATA%\ruststrata-ui\settings.json persistence
  window.rs      multi-monitor window position restore/clamping at startup
  tray.rs        system tray icon + Show/Quit menu (close-to-tray)
assets/
  rust.png       tray icon (32x32 RGBA)
```

`rust.exe` (34 MB) is intentionally **not** tracked in git; see `.gitignore`.

## Known limitations

- Speed-log parsers target the 1.8.5 log formats (`prefill N tok/s`,
  `decode N tok/s`, `N tok/s | tg`, `N MB of VRAM free`, …). A mismatch shows a
  warning on the dashboard; the raw log is always shown regardless.
- `--pretty` needs a real terminal, so the GUI runs the engine in its default
  timestamped-log mode.
- `--mtp` cannot yet be passed as a bare flag (no value); enter a number or
  leave it empty for the engine default.
- `/metrics` and `/v1/vram` response schemas are undocumented, so they are
  displayed raw until field names are confirmed against a live server.

## Credits

This GUI is a front-end for the original **Rusting Strata** inference engine —
all credit for the engine itself goes to its authors:
[https://github.com/RustingStudio/RustingStrata](https://github.com/RustingStudio/RustingStrata).

## License

MIT — see [LICENSE](LICENSE).
