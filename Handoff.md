# Handoff.md

> Single source of truth for project state. **Update this file in every
> commit** (see `Agent.md`). Last updated: 2026-12-17, after scaffold commit.

## Current state

**Phase:** scaffold complete, awaiting first build in the user's sandbox.
**Repo:** local git, branch `master`. Commits:

| Commit | What |
|---|---|
| `6952a71` | chore: initialize repo with README and gitignore (rust.exe excluded) |
| `5620464` | feat: initial scaffold — egui app with run form, terminal, dashboard, settings |

**Version:** 0.1.0 (not yet tagged; tag `v0.1.0` after the user confirms the
first successful build).

## Decisions made (user-approved)

| Topic | Decision |
|---|---|
| GUI framework | egui/eframe (pure cargo, no Node toolchain) |
| First scope | `chat` + `serve` subcommands |
| Telemetry | Both: scrape speed logs **and** poll serve `/metrics` + `/v1/vram` |
| Engine path | Settings field; default = `rust.exe` next to the GUI exe |
| Build policy | Never build/install in this workspace; user builds elsewhere |

## What exists

- `Cargo.toml` — eframe/egui 0.38, rfd 0.18, sysinfo 0.40, ureq 3, serde,
  anyhow, crossbeam-channel, regex, dirs. Rust 1.95+ / edition 2024.
- `src/cli_spec.rs` — declarative spec of ~60 options for chat/serve
  (transcribed from `rust.exe --help` of 1.8.5), argv builder, preset
  read/write in the engine's `name = value` format.
- `src/runner.rs` — spawn with piped stdio, line-reader threads, chat stdin
  pipe, `taskkill /T /F` tree-kill on Windows.
- `src/telemetry.rs` — ANSI stripper, speed-log regex parsers, serve HTTP
  polling (`/metrics`, `/v1/vram`, raw bodies).
- `src/sysstats.rs` — 1 Hz sampler: CPU %, RAM, GPU VRAM via sysinfo `Gpus`.
- `src/app.rs` — Run / Terminal / Dashboard / Settings tabs; stat cards;
  decode-speed sparkline; command preview; version check vs 1.8.5.
- `src/settings.rs` — `%APPDATA%\ruststrata-ui\settings.json` persistence.
- `Agent.md` — workspace rules (commit + Handoff discipline, no-build rule).
- `CHANGELOG.md`, `README.md` — docs.

## Known risks / unverified

1. **Never compiled.** APIs were verified against docs.rs for the pinned
   versions, but expect possible first-build errors. Likely trouble spots:
   - `sysinfo` 0.40 `Gpu::usage()` return type (assumed `Option<f32>`)
   - eframe 0.38 `AppCreator` error type (assumed `Ok(Box::new(app))` works)
   - `CollapsingHeader::default_open`, `Painter::line/hline/text` signatures
2. **Log regexes** target 1.8.5 formats seen in binary strings; unverified
   against a live run (no GGUF model available here). Dashboard warns when
   tok/s lines don't parse.
3. **`/metrics` and `/v1/vram` schemas unknown** — shown raw until confirmed
   against a live `serve` instance.
4. `--mtp` bare flag (no value) not expressible yet; number or empty only.
5. `--pretty` needs a real TTY — GUI runs default timestamped-log mode.

## Next steps (in order)

1. **User builds** in their sandbox: `cargo build --release`; paste any
   compiler errors back for fixing (fix → commit → update Handoff).
2. Verify live behavior against a real GGUF: log formats, chat stdin,
   serve startup, `/metrics` + `/v1/vram` schemas → then upgrade dashboard
   from raw JSON to parsed fields.
3. Extend spec to `generate` / `bench` if wanted.
4. Tag `v0.1.0` once the user confirms a working build.

## How to resume

Read `Agent.md` (rules), this file (state), then `src/` as needed. Start
every session by checking `git log --oneline -5` and `git status`.