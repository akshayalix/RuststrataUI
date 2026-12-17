# Changelog

All notable changes to this project are documented here.
Format follows [Keep a Changelog](https://keepachangelog.com/); versioning follows SemVer.

## [Unreleased]

## [0.1.0] - 2026-12-17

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

### Known limitations (planned for 0.2.x)
- Speed-log parsing targets rustingstrata 1.8.5 log formats; a version mismatch shows a
  warning but the raw log remains visible.
- `--mtp` cannot yet be passed as a bare flag (no value); enter a number or leave empty.
- `/metrics` and `/v1/vram` response schemas are not documented, so they are shown raw
  until field names are confirmed against a live server.