# RuststrataUI

A native GUI front-end for the `rust.exe` (rustingstrata) inference engine CLI.

- **Target CLI:** `rust.exe` — rustingstrata **1.8.5** (Windows x86_64)
- **Status:** feasibility phase — design discussion in progress, no code yet
- **Build:** not built in this workspace; the app is built elsewhere with Cargo

## Planned features

- Form UI generated from the CLI's argument surface (booleans, inputs, file pickers)
- In-app terminal view of the engine's stdout/stderr logs
- Telemetry dashboard: tokens/s, prefill speed, context usage, CPU, system RAM, VRAM
- Preset save/load in the engine's own `--preset` format
- Semantic versioning + git tags

## Layout

`rust.exe` is intentionally not tracked in git (34 MB, platform binary).
Place it next to the built GUI executable, or point the GUI at it in settings.