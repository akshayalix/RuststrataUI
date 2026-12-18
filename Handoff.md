# Handoff.md

> Single source of truth for project state. **Update this file in every
> commit** (see `AGENTS.md`). Last updated: 2026-12-18, after first-build fixes.

## Current state

**Phase:** first sandbox build ran and failed with 11 compile errors; all
fixes applied and statically reviewed — awaiting the second build.
**Repo:** local git, branch `master`. Commits:

| Commit | What |
|---|---|
| `6952a71` | chore: initialize repo with README and gitignore (rust.exe excluded) |
| `5620464` | feat: initial scaffold — egui app with run form, terminal, dashboard, settings |
| *(this commit)* | fix: adapt to egui 0.38 panel API, sysinfo 0.40 `Gpus` Result, ureq 3 body API (first-build errors) |

(Hash omitted for the fix commit because the Handoff is committed together
with the change it describes; see `git log --oneline -5`.)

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
| egui panel API | egui 0.34+ removed `TopBottomPanel`/`SidePanel`; use the unified `egui::Panel` and `CentralPanel::show(&mut Ui, …)` — panels are shown on a `Ui`, never on a `Context` |
| ureq 3 bodies | `Response::into_string()` is gone; read via `body_mut().read_to_string()` |
| sysinfo 0.40 GPUs | `Gpus::new()` returns `Result`; degrade gracefully instead of failing the sampler |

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
- `AGENTS.md` — workspace rules (commit + Handoff discipline, no-build rule).
- `CHANGELOG.md`, `README.md` — docs.

## Known risks / unverified

1. **First build failed; fixes not yet compiler-verified** (no-build rule).
   The reported errors were all type/lookup errors, which rustc reports before
   borrow-checking — expect the next build may still surface borrow-check or
   later-phase errors. Still unverified by a compiler:
   - `sysinfo` 0.40 `Gpu::usage()` return type (assumed `Option<f32>`)
   - `CollapsingHeader::default_open`, `Painter::line/hline/text` signatures
   - eframe 0.38 `AppCreator` error type (assumed `Ok(Box::new(app))` works —
     likely fine: no error was reported at `main.rs`)
   - New `Panel`/`CentralPanel` `show(ui, …)` calls and the restructured
     `Kind::File`/`Kind::Dir` match arm (verified against docs.rs 0.38.1)
2. **Log regexes** target 1.8.5 formats seen in binary strings; unverified
   against a live run (no GGUF model available here). Dashboard warns when
   tok/s lines don't parse.
3. **`/metrics` and `/v1/vram` schemas unknown** — shown raw until confirmed
   against a live `serve` instance.
4. `--mtp` bare flag (no value) not expressible yet; number or empty only.
5. `--pretty` needs a real TTY — GUI runs default timestamped-log mode.

## Next steps (in order)

1. **User rebuilds** in their sandbox: `cargo build --release`; paste any
   remaining compiler errors back for fixing (fix → commit → update Handoff).
   The fix-commit CHANGELOG entries fold into `v0.1.0` when it is tagged.
2. Verify live behavior against a real GGUF: log formats, chat stdin,
   serve startup, `/metrics` + `/v1/vram` schemas → then upgrade dashboard
   from raw JSON to parsed fields.
3. Extend spec to `generate` / `bench` if wanted.
4. Tag `v0.1.0` once the user confirms a working build.

## How to resume

Read `AGENTS.md` (rules), this file (state), then `src/` as needed. Start
every session by checking `git log --oneline -5` and `git status`.
