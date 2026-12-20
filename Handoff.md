# Handoff.md

> Single source of truth for project state. **Update this file in every
> commit** (see `AGENTS.md`). Last updated: 2026-12-20 — Impulse restyle
> **complete** (phases 1–7); shipped as **0.2.0** (untagged, pending user
> approval). Runtime verification against a real engine is next.

## Current state

**Phase:** Impulse restyle **complete** — shipped as **0.2.0** (untagged). All
four decisions confirmed (UI_IMPULSE.md §5). Phase 1 bundled the OFL Chakra
Petch + JetBrains Mono fonts (`assets/fonts/`) and the theme layer
(`src/fonts.rs` + `src/theme.rs`); phases 2–7 rewrote `src/app.rs` into the
Impulse shell — 52px top bar (brand + command selector + Start/Stop), 220px
sidebar nav, 30px status strip, and the four restyled tab bodies (Run /
Terminal / Dashboard / Settings) — on top of the unchanged engine/telemetry
logic. **Next:** runtime verification against a real GGUF (the app has never
been run), then tag 0.2.0 on user approval.
**Repo:** local git, branch `master`. Commits:

| Commit | What |
|---|---|
| `6952a71` | chore: initialize repo with README and gitignore (rust.exe excluded) |
| `5620464` | feat: initial scaffold — egui app with run form, terminal, dashboard, settings |
| `7174123` | fix: adapt to egui 0.38 panel API, sysinfo 0.40 `Gpus` Result, ureq 3 body API (first-build errors) |
| `a075eab` | chore: `#[allow(dead_code)]` on reserved fields (silences 5 build warnings) |
| `79d2946` | feat: version-agnostic engine targeting, silent Stop, UI research notes |
| `9e73a45` | docs: fold changelog into the 0.1.0 release; tag `v0.1.0` |
| *(previous)* | chore: ignore `/build/` folder |
| *(previous)* | docs: Impulse design-language research + egui restyle plan (`UI_IMPULSE.md`); gitignore `/ref/` |
| `0be8840` | feat: bundle OFL fonts + Impulse theme tokens (restyle phase 1) |
| *(this commit)* | feat: Impulse restyle — sidebar layout, status strip, restyled tabs (phases 2–7), release 0.2.0 |

(Hash omitted for the latest commit because the Handoff is committed together
with the change it describes; see `git log --oneline -5`.)

**Version:** **0.2.0** (Impulse restyle) — bumped + changelogged, **untagged**.
`v0.1.0` was tagged 2026-12-18. Do **not** tag `v0.2.0` until the user approves
(after a runtime check).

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
| UI restyle | Target look = **Impulse "hud" preset** (user-supplied reference, 2026-12-20): dark tactical HUD, lime `#c6ff3d` accent, uppercase tracked Chakra Petch + JetBrains Mono, hairline borders, zero radius, no glow/blur. Full brief + phased plan in `UI_IMPULSE.md`; layout direction A (sidebar + top bar + bottom status strip) recommended. **Reference code is GPL-3.0 — reimplement the look, never copy code/assets; fonts are OFL (bundle official copies).** Open decisions: accent, font bundling, scope (UI_IMPULSE.md §5) |
| UI restyle decisions | **Confirmed by user 2026-12-20:** (1) layout = **sidebar + top bar + bottom status strip** (direction A); (2) accent = **lime `#c6ff3d`**; (3) **bundle OFL Chakra Petch + JetBrains Mono** (done — `assets/fonts/`, a subset of the gitignored `fonts/` downloads). Implementation **complete 2026-12-20**: phases 1–7 landed as **0.2.0** (untagged); runtime verification pending. |
| Reference project | `ref/impulse/` is gitignored (`/ref/`): kept on disk for research, never committed (GPL-3.0) |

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
- `src/app.rs` — Impulse shell (top bar / sidebar nav / status strip) + the four
  restyled tabs (Run / Terminal / Dashboard / Settings); stat cards;
  decode-speed sparkline; command preview; engine-version display. Engine /
  telemetry logic unchanged from 0.1.0.
- `src/fonts.rs` — bundled OFL font registration (Chakra Petch + JetBrains
  Mono; weight-specific named families).
- `src/theme.rs` — Impulse "hud" theme: §1.1 color tokens, §1.2 text-role
  scale, `apply()` (fonts + text styles + surfaces / hairlines / zero radius +
  4px-grid spacing).
- `assets/fonts/` — bundled OFL font subset + licenses + provenance README.
- `src/settings.rs` — `%APPDATA%\ruststrata-ui\settings.json` persistence.
- `UI_RESEARCH.md` — earlier UI design research (superseded by `UI_IMPULSE.md`).
- `UI_IMPULSE.md` — **the restyle brief** (now implemented in 0.2.0): Impulse
  token system, component recipes, egui 0.38 mechanisms (verified against
  source), phased plan.
- `ref/impulse/` — reference project on disk, gitignored, research-only.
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
6. **Restyle not runtime-verified.** Phases 1–7 are compile-checked by
   inspection only (no builds here); the bundled fonts, `theme::apply` and the
   new shell/tabs have never been run. Watch for: missing-glyph fallbacks
   (geometric shapes ■ ▶ ▸ may fall back to a built-in font), `WidgetVisuals`
   state coverage, and whether the accent-filled Start button shows a hover wash
   (an explicit `.fill()` may override the hovered visual — needs `Frame::begin`
   if so).
7. **Restyle polish deferred** (acceptable for 0.2.0): the brand pulse is
   painted at the top bar's content baseline (a few px above the true bottom
   hairline); sidebar nav labels are bold but untracked (painter text can't bake
   letter-spacing); log lines are not row-striped. Revisit if the look needs
   tightening after a real run.

## Next steps (in order)

1. **Runtime-verify the restyle** against a real GGUF: fonts/glyphs render,
   theme surfaces + hairlines look right, top bar / sidebar / status strip lay
   out at the 940×620 min and 1280×860 default, Start/Stop + command selector
   work, the four tabs render. Fix anything that looks off (hover wash, pulse
   placement, nav tracking).
2. **Tag `v0.2.0`** once the user approves the look (do not tag before then).
3. Verify live engine behavior: log formats, chat stdin, serve startup,
   `/metrics` + `/v1/vram` schemas → then upgrade dashboard from raw JSON to
   parsed fields.
4. Extend spec to `generate` / `bench` if wanted.

## How to resume

Read `AGENTS.md` (rules), this file (state), then `src/` as needed. Start
every session by checking `git log --oneline -5` and `git status`.
