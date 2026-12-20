# Changelog

All notable changes to this project are documented here.
Format follows [Keep a Changelog](https://keepachangelog.com/); versioning follows SemVer.

## [Unreleased]

### Added
- Bundled the official OFL **Chakra Petch** + **JetBrains Mono** fonts
  (`assets/fonts/`, with licenses + a provenance README; the full upstream
  downloads stay in the gitignored `fonts/` folder) and added the Impulse theme
  layer: `src/fonts.rs` (family registration, weight-specific named families)
  and `src/theme.rs` (UI_IMPULSE.md §1.1 color tokens, §1.2 text-role scale,
  `apply()` for surfaces / hairlines / zero radius / 4px-grid spacing). The
  theme is installed once on the first frame. The sidebar / status-strip layout
  restyle that consumes it lands next, as 0.2.0.
- `UI_IMPULSE.md`: design brief for the planned restyle, researched from the
  `ref/impulse/` reference project (GPL-3.0, GPUI-based) — its full token
  system ("hud" preset: near-black surfaces, lime `#c6ff3d` accent, uppercase
  tracked Chakra Petch + JetBrains Mono values, hairline borders, zero radius,
  no glow/blur), component recipes, the egui 0.38 mechanisms to implement them
  with, and a phased restyle plan (sidebar layout, status strip, per-tab
  restyle). Not implemented yet; open decisions listed in §5 of that file.
- `ref/` added to `.gitignore`: the reference project is kept on disk for
  research but never committed (GPL-3.0 code must not enter this MIT repo).

## [0.1.0] - 2026-12-18

### Added
- Initial scaffold: egui/eframe native window with Run / Terminal / Dashboard / Settings tabs.
- Declarative argument spec for `rust.exe` subcommands `chat` and `serve`
  (booleans as toggles, inputs as fields, enums as dropdowns, file args with Browse buttons).
- Engine process runner: piped stdout/stderr captured into an in-app terminal log,
  ANSI stripping, stdin pipe for interactive `chat`, whole-process-tree kill on Windows.
- Telemetry: speed-log parser (prefill/decode tok/s, VRAM-free and RAM-reserved hints)
  plus `/metrics` and `/v1/vram` polling when running `serve`.
- Dashboard: tok/s cards and sparkline, CPU / system RAM / GPU VRAM sampling via `sysinfo`.
- Settings persisted to `%APPDATA%\ruststrata-ui\settings.json`; engine path configurable
  (defaults to the folder next to the GUI executable).
- Preset save/load in the engine's own `--preset` (`name = value`) file format.
- Git repository initialized; `rust.exe` intentionally excluded from tracking.
- `UI_RESEARCH.md`: research notes and layout proposals for the planned UI
  restyle (egui 0.37/0.38 capabilities, design principles, app-specific
  checklist). Not implemented yet.

### Changed
- Engine targeting is now **version-agnostic**: no pinned `1.8.5` target
  version, no pass/fail coloring in Settings — the GUI just displays whatever
  version `rust.exe --version` reports (window title no longer names a target
  either). Telemetry parsers keep their 1.8.5-verified formats; unparsed lines
  warn instead of failing, which is the signal to re-verify for new releases.
- Silenced the 5 dead-code warnings from the first successful release build by
  marking reserved-for-future-use fields `#[allow(dead_code)]` (event/sample
  timestamps, `EngineRun::argv`/`started`, `GpuSample::usage_pct`).
  No behavior change.

### Fixed
- Pressing **Stop** no longer flashes a console window: `taskkill` now runs
  with `CREATE_NO_WINDOW`.
- First sandbox build (11 errors) — adapted code to the pinned dependency APIs:
  - egui 0.38 unified panel API: `TopBottomPanel` is gone; now uses
    `egui::Panel::top(..).show(ui, ..)` and `CentralPanel::default().show(ui, ..)`
    (panels take `&mut Ui`, not `&Context`).
  - sysinfo 0.40: `Gpus::new()` returns `Result`; sampler degrades gracefully
    (CPU/RAM keep sampling) when GPU enumeration fails.
  - ureq 3: response bodies read via `body_mut().read_to_string()`
    (`Response::into_string()` no longer exists).
- `write_preset` never passed the built string to `fs::write` (would not have
  saved anything even if it compiled).
- Runner: stdout/stderr reader threads unified behind a generic helper
  (the old array mixed `ChildStdout`/`ChildStderr`), and line iteration uses
  the `Lines` iterator correctly.
- `Kind::File { gguf } | Kind::Dir` or-pattern restructured (gguf filter now
  resolved via `matches!`); minor warning cleanups (unused import, `mut`).

### Known limitations (planned for 0.2.x)
- Speed-log parsing targets the log formats verified in rustingstrata 1.8.5; an
  unrecognized format shows a warning but the raw log remains visible (the GUI
  itself is version-agnostic).
- `--mtp` cannot yet be passed as a bare flag (no value); enter a number or leave empty.
- `/metrics` and `/v1/vram` response schemas are not documented, so they are shown raw
  until field names are confirmed against a live server.
- UI is functional-first; a visual restyle is planned (see `UI_RESEARCH.md`).
