# Handoff.md

> Single source of truth for project state. **Update this file in every
> commit** (see `AGENTS.md`). Last updated: 2026-12-18, after version-agnostic
> targeting + silent Stop + UI research.

## Current state

**Phase:** first successful build done; two user-requested changes landed
(version-agnostic engine targeting, silent Stop) plus UI design research
(`UI_RESEARCH.md`) for the planned restyle. Awaiting rebuild/confirmation to
tag `v0.1.0`; UI restyle is the next feature work after that.
**Repo:** local git, branch `master`. Commits:

| Commit | What |
|---|---|
| `6952a71` | chore: initialize repo with README and gitignore (rust.exe excluded) |
| `5620464` | feat: initial scaffold — egui app with run form, terminal, dashboard, settings |
| `7174123` | fix: adapt to egui 0.38 panel API, sysinfo 0.40 `Gpus` Result, ureq 3 body API (first-build errors) |
| `a075eab` | chore: `#[allow(dead_code)]` on reserved fields (silences 5 build warnings) |
| *(this commit)* | feat: version-agnostic engine targeting, silent Stop, UI research notes |

(Hash omitted for the latest commit because the Handoff is committed together
with the change it describes; see `git log --oneline -5`.)

**Version:** 0.1.0 (not yet tagged; tag `v0.1.0` once the user confirms the
clean rebuild runs correctly).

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
| Engine versioning | **Version-agnostic** (2026-12-18): never gate on or judge the engine version; display what `rust.exe --version` reports. Parsers keep 1.8.5-verified formats; the dashboard's unparsed-line warning is the re-verification signal. Do not re-add a pinned target. |
| UI restyle | Planned after `v0.1.0` (likely 0.2.x); brief in `UI_RESEARCH.md` — decide sidebar-vs-top-tabs direction first |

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
- `UI_RESEARCH.md` — UI design research + restyle brief (not yet implemented).
- `AGENTS.md` — workspace rules (commit + Handoff discipline, no-build rule).
- `CHANGELOG.md`, `README.md` — docs.

## Known risks / unverified

1. **Build verified; runtime not yet.** The release build compiles clean, so
   all previously uncertain APIs are confirmed by the compiler
   (`Panel`/`CentralPanel::show(&mut Ui, …)`, `Gpus::new()` Result,
   `Gpu::usage()`, `Painter::line/hline/text`, `CollapsingHeader::default_open`,
   `AppCreator`'s `Ok(Box::new(..))`). What remains unverified is *behavior*:
   the app has never been run against a real engine.
2. **Log regexes** target formats verified in 1.8.5; unverified against a
   live run (no GGUF model available here). Dashboard warns when tok/s lines
   don't parse — that warning is the signal to re-verify formats for newer
   engine releases (GUI itself is version-agnostic now).
3. **`/metrics` and `/v1/vram` schemas unknown** — shown raw until confirmed
   against a live `serve` instance.
4. `--mtp` bare flag (no value) not expressible yet; number or empty only.
5. `--pretty` needs a real TTY — GUI runs default timestamped-log mode.

## Next steps (in order)

1. **User rebuilds** in their sandbox and runs the app (verify: Stop no
   longer flashes a console; Settings shows the engine version without
   target coloring); on confirmation, tag `v0.1.0` and fold the
   `[Unreleased]` CHANGELOG entries into the 0.1.0 section.
2. Verify live behavior against a real GGUF: log formats, chat stdin,
   serve startup, `/metrics` + `/v1/vram` schemas → then upgrade dashboard
   from raw JSON to parsed fields.
3. **UI restyle** per `UI_RESEARCH.md`: pick layout direction A (sidebar)
   or B (polished top tabs) with the user, then implement the checklist.
4. Extend spec to `generate` / `bench` if wanted.

## How to resume

Read `AGENTS.md` (rules), this file (state), then `src/` as needed. Start
every session by checking `git log --oneline -5` and `git status`.
