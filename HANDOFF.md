# HANDOFF.md

> Single source of truth for project state. **Update this file in every
> commit** (see `AGENTS.md`). Last updated: 2027-01-02 — **0.15.0**
> (single-instance guard: Windows named mutex acquired before settings/GUI
> startup; a second launch exits and restores/focuses the existing window)
> is committed and awaits the user's build; **0.14.0** (CLI argument spec
> synced to rustingstrata **1.9.8**: new `--kv-codec` in Serving, `--arena`
> tooltip refreshed) awaits the user's build; **0.13.0** (CLI argument spec
> synced to rustingstrata **1.9.3**: new
> `--watchdog`, `--resident-layers`, `--weight-stream`, the `--kv-stream` group
> and `--ctx-checkpoints` / `--checkpoint-min-step`; `--backend` gained `metal`,
> `--k`/`--v` gained `f32`) is **built and user-confirmed clean** (2026-12-31,
> "build without any errors"); tag awaits explicit approval; **0.12.0**
> (status-bar RESET button: all command arguments back to engine defaults,
> persisted immediately; borderless label, accent color on hover) is
> **built and user-confirmed**, tag awaits explicit approval; **0.11.1**
> (Run-tab section headings are now click targets: clicking the title text
> toggles the section, not just the arrow) awaits the user's build;
> **0.11.0**
> (Run-tab section collapse state persisted to `settings.json`) awaits the
> user's build; **0.10.0**
> (smooth dashboard graph interpolation; its pass also gained the README
> credits section for the original Rusting Strata repo) awaits the user's
> build; **0.9.1**
> (engine auto-discovery fallback: `rust.exe`, then the released
> `rustingstrata-windows-x86_64.exe`) is untagged, awaiting build; **0.9.0**
> (selectable accent color) is built and user-confirmed and its tag awaits
> explicit approval. The README embeds the 0.9.0 Run-tab screenshot and now
> documents the engine-name fallback. Follows 0.8.1 (Run-tab grid spacing) and
> 0.8.0 (CLI argument spec synced to rustingstrata 1.9.1); neither 0.9.x nor
> 0.8.x is tagged yet. 0.7.0 (window position), 0.6.0 (close-to-tray) and
> 0.5.8 (MIT `LICENSE`) are also still untagged. Follows 0.5.7 (tagged
> `v0.5.7`). Remaining (optional): deeper runtime checks against a real GGUF,
> then live-engine verification; re-verify the "MB of VRAM free" log format
> (serve emits none in the field).

## Current state

**Phase:** Impulse restyle **released** (`v0.2.0`, tagged 2026-12-20) and a
**0.2.1 UI-fix pass** written 2026-12-22 against the user's screenshots.
Phases 1–7: OFL Chakra Petch +
JetBrains Mono fonts (`assets/fonts/`), theme layer (`src/fonts.rs` +
`src/theme.rs`), and the Impulse shell in `src/app.rs` (52px top bar, 220px
sidebar nav, 30px status strip, four restyled tabs) over the unchanged
engine/telemetry logic. The user's build of 0.2.0 failed with 38 compile
errors — all API mismatches introduced in the restyle (see **Build findings**
below). The five verified fixes landed in `e2283f6`; the first rebuild cleared
all 38 and surfaced one masked borrow-check error (`FontFamily` move, E0382),
fixed in `844b383`. The second rebuild is **clean — 0 errors, 0 warnings** —
but the first launch **panicked**: `Failed to find Name("heading") in
Style::text_styles`, with only the pristine egui defaults listed. Root cause +
fix under **Runtime findings** below. egui/eframe 0.38 is the correct,
intended stack; "Impulse" is a design language (`UI_IMPULSE.md`) applied
through egui's theme layer, not a separate library. The user then rebuilt and ran: **the Impulse shell renders and works
correctly** (user-confirmed 2026-12-20), and **approved tagging** — `v0.2.0`
is tagged. **0.2.1 (this pass) — built, user-confirmed and tagged 2026-12-22:**
fixes the two layout bugs the user reported — the Run-tab scrollbar parked
mid-panel and the dashboard's stat cards collapsing to one character per line —
and restyles the checkboxes. The first build reported exactly one error (`E0382`
in `sparkline`, see **Build finding — 0.2.1**); after that fix the build is
clean and the user confirms all three changes are applied, then approved the
tag. See **0.2.1 UI pass** below. **Next (optional):** deeper runtime checks
against a real GGUF, then live-engine verification.

**0.3.0 (this pass) — settings persistence**, written 2026-12-22 at the user's
request ("remember all the options we used last time"): the window reopens at
its last-used size and every argument value (model, mmproj, …) survives a
restart. Also **fixes a latent 0.1.x–0.2.x bug**: `App` edited its own clone
of `settings.values` while every `save()` wrote the stale load-time copy, so
argument values were never actually persisted. Storage stays at
`%APPDATA%\ruststrata-ui\settings.json` (the user floated "settings.json next
to the exe" and withdrew it once the existing location was pointed out). Size
is stored in egui points using egui-winit's own `WindowGeometry` math
(physical px ÷ `pixels_per_point`; `with_inner_size` reads the same units —
verified against the 0.38.1 source), captured only in the window's normal
state. Edits debounce-save ~0.5 s after the last change; engine start/stop,
command switch, preset load and `App::on_exit` write immediately. See
**0.3.0 settings persistence** below.

**0.4.0 (this pass) — serve-only command**, written 2026-12-24 at the user's
request (with a screenshot of the top-bar selector): the command selector (the
dropdown offering `serve` / `chat`) and the interactive `chat` stdin box on
the Terminal tab were removed, and `serve` became the fixed default command
(`const COMMAND: &str = "serve"` in `src/app.rs`). `Settings.last_command` was
dropped; older settings files still load (serde ignores unknown fields). See
**0.4.0 serve-only command** below.

**0.4.1 (this pass) — top-bar pulse artifact**, written 2026-12-24 after the
user's screenshot of a stray caret in the top bar: `paint_pulse` painted the
brand ECG beat at the content cursor (a quarter of the bar's width, mid-bar)
instead of the bottom hairline — the deferred "pulse placement" polish from
the 0.2.0 open list. The pulse was removed (the bar already ends in the panel
separator hairline); `ACCENT_EDGE` stays as a reserved token. See
**0.4.1 pulse artifact** below.

**0.5.0 (this pass) — raw serve metrics removed**, written 2026-12-24 after
the user asked to drop the Dashboard's "serve /metrics (raw)" and "serve
/v1/vram (raw)" sections. The whole feeding chain went with them: the 1 Hz
`telemetry::fetch_serve_metrics` poll, the `metrics_rx` / `serve_metrics` /
`serve_vram` / `metrics_due` fields, `cli_spec::serve_addr` and the `ureq`
dependency (last use). Engine-log hints + the Terminal raw log remain the
telemetry surfaces. See **0.5.0 raw serve metrics** below.

**0.5.5 (this pass) — VRAM units + memory-card chart scale**, written
2026-12-24 after the user's dashboard screenshot: the VRAM card read
"235.6 / 12113.0 GiB" on a 12 GB RTX 3060 and its sparkline was a solid block
pinned to the top, while the GPU / CPU / System-RAM charts looked right. Two
independent defects: sysinfo 0.40 returns GPU memory in **bytes** but the
sampler divided once, as if KiB (1024× inflation); and `sparkline` scaled its
y-axis to the observed maximum, pinning any near-constant memory footprint at
100% of the chart. The sampler now converts bytes → MiB; `DashCard` gained a
 `scale` field and the memory cards pass total capacity (over-capacity samples
 clamp to the chart top). See **0.5.5 — VRAM units + memory-card chart scale**
 below.

**0.5.6 (this pass) — live VRAM read via nvidia-smi**, written 2026-12-24
after the user reported the VRAM card stuck at "0.2" in idle, running and
generating states while Task Manager / nvidia-smi showed the engine's real
allocations, and the Log tab showed no "MB of VRAM free" lines at all.
sysinfo 0.40's Windows path re-queries `QueryVideoMemoryInfo` on every
`Gpus::refresh()` (verified against the 0.40 source on docs.rs), so the freeze
is a per-process DXGI read anomaly in the field, not crate caching; the fix
sources GPU memory + utilization from `nvidia-smi` when present (~5 s cadence,
`CREATE_NO_WINDOW`, MiB / percent), with sysinfo `Gpus` as the fallback for
non-NVIDIA machines. See **0.5.6 — live VRAM read via nvidia-smi** below.
**0.5.7 (this pass) — nvidia-smi column mapping**, written 2026-12-25 after
the user's second dashboard screenshot (VRAM still "0.0 / 11.2 GiB" with a
flat graph and the GPU card at "12288 %"): the 0.5.6 sampler parsed
`name,utilization.gpu,memory.used,memory.total` but assigned the columns
rotated — utilization to `used_mib`, `memory.used` to `total_mib`,
`memory.total` to `usage_pct`. Every wrong number in the screenshot falls out
of that rotation, so the telemetry was healthy and only the mapping was
wrong; the user's option 2 (remove the dashboard section) was not needed.
The user's build then confirmed the pass in the field on 2026-12-25
("Perfectly working") and approved the release — `v0.5.7` is tagged. See
**0.5.7 — nvidia-smi column mapping** below.

**0.5.8 (this pass) — MIT license**, written 2026-12-25 on user request:
`Cargo.toml` has declared `license = "MIT"` since the initial scaffold but
the repo held no LICENSE file; the standard MIT text (Copyright (c) 2026
akshayalix) is now at the root and the README points at it. No code changes.
See **0.5.8 — MIT license file** below.

**0.10.0 (this pass) — smooth dashboard graph updates**, written 2026-12-28
at the user's request. The user first asked for "smooth graph interpolations
in the dashboard section" and about an app icon, then clarified that the real
issue was **instant graph updates** ("updates were instant like changing
suddenly which looked like lagging") — they want the transition between the
old and new sample state eased over time. The icon request was withdrawn
("skip the app icon leave it as it is") — no icon change was made. Dashboard
charts now ease from the previous displayed curve to the new curve over ~400
ms via a `SeriesMotion` state per chart, in addition to the monotone cubic
spline curve look. Version 0.9.1 → 0.10.0. README feature list refreshed to
call the Terminal tab the **Log tab** and drop the removed chat stdin box. See
**0.10.0 — smooth dashboard graph updates** below.

**0.9.1 — engine auto-discovery fallback**, written 2026-12-28 at
the user's suggestion ("should we add in our app to look for either
'rust.exe' or the original name?"): with an empty Settings engine path,
`resolve_engine_path` now tries `rust.exe` next to the GUI exe first and falls
back to the released engine filename `rustingstrata-windows-x86_64.exe` — a
freshly downloaded engine works without renaming. Explicit Settings paths still
win; the Settings path hint and the README **Building** section were updated
to match (the rename is now described as optional). Version 0.9.0 → 0.9.1.

**0.9.0 — selectable accent color**, written 2026-12-28 from the
user's reference screenshot: a Settings **Color / Accent** section with six
circular swatches (violet, cyan, orange, green, pink, lime-default) and a
selection ring; the formerly hard-coded lime accent is now a runtime palette
(`theme::Accent`) derived from the chosen hue and persisted as `accent` in
settings.json. See **0.9.0 — selectable accent color** below.

**0.8.1 — Run-tab argument grid spacing**, written 2026-12-27
after the user's screenshot showed the option labels and entry fields packed
too tightly. The two-column argument grid spacing in `src/app.rs` moved from
`[12.0, 8.0]` to `[20.0, 12.0]` points. Version 0.8.0 → 0.8.1. See
**0.8.1 — Run-tab argument grid spacing** below.

**0.8.0 — CLI argument spec synced to rustingstrata 1.9.1**, written
2026-12-27 on user request ("update the cli args/flags with latest version"). `rust.exe --version` reports **rustingstrata 1.9.1**; `serve --help`
(and `chat --help`) were re-transcribed into `src/cli_spec.rs`. New options:
`--ple-rows`, the control-vector group (`--control-vector`,
`--control-vector-scaled`, `--control-vector-layer-range`, `--cvec-mode`,
`--cvec-dir`, `--cvec-off`), `--llama-numerics`, `--verbose`,
`--fixed-experts`, `--tail-skip` and `--kv-host`. No flags were removed.
`--k`/`--v` gained `q5`, `--kv` and `--reasoning-effort` became free-text
fields for K-V pairs and numeric efforts, and a two-token `arity` handles
`--control-vector-layer-range <FIRST> <LAST>`. See **0.8.0 — CLI argument
spec synced to rustingstrata 1.9.1** below.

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
| `e50dbde` | feat: Impulse restyle — sidebar layout, status strip, restyled tabs (phases 2–7), release 0.2.0 |
| `e2283f6` | fix: correct egui 0.38 API usage in restyle — all 5 Build-findings fixes applied |
| `844b383` | fix: clone `FontFamily` at both `prop` use sites (E0382, masked by the first 38 errors) |
| `1130552` | fix: install Impulse theme in the app creator (first-launch panic: `TextStyle::Name` not found) |
| `e3afa81` | docs: record the first successful 0.2.0 build + run |
| `961adf3` | docs: tag `v0.2.0` (user-approved) |
| `5fddede` | fix: 0.2.1 UI pass — scrollbar to the panel edge, Impulse checkboxes, dashboard card + sparkline grid |
| `476ae12` | fix: read sparkline's last point before `Painter::line` moves the Vec (E0382) |
| `668a4fe` | docs: record the clean 0.2.1 build + user confirmation |
| `da782a3` | docs: tag `v0.2.1` (user-approved) |
| `e156e32` | docs: record the 2026-12-22 workspace cleanup (scratch + Exo 2 removed) |
| `ff937c4` | feat: persist window size + last-used arguments (0.3.0) |
| `cd44913` | feat: remove serve/chat selector; serve is the only command (0.4.0) |
| `d21160c` | fix: drop dead stdin machinery from runner (0.4.0, warning-free) |
| `47e25ef` | docs: record the clean 0.4.0 build + user confirmation |
| `5530a24` | docs: tag `v0.4.0` (user-approved) |
| `9c84856` | fix: remove mis-anchored brand pulse from top bar (0.4.1) |
| `f41079d` | feat: remove raw serve metrics panels + HTTP poll chain (0.5.0) |
| `eaa0435` | fix: center log-tab toolbar controls; rename Terminal section to Log (0.5.1) |
| `a53cf19` | fix: restore shrink-wrapped log-tab toolbar row (0.5.2) |
| `f1ba1e2` | fix: centre log-tab toolbar row via allocate_ui_with_layout; widen gap (0.5.3) |
| `6ee0194` | fix: inset status bar content from window frame (0.5.4) |
| `ad7cc9d` | fix: VRAM bytes→MiB + memory-card sparkline scale (0.5.5) |
| `e4ad0fd` | fix: live VRAM / GPU read via nvidia-smi (0.5.6) |
| `58ef9af` | chore: gitignore `setup_rust.md` (user commit) |
| `384247d` | fix: nvidia-smi column mapping (0.5.7) |
| `497497f` | docs: record the clean 0.5.7 build + user confirmation |
| `38ac567` | docs: tag v0.5.7 (user-approved) — tag `v0.5.7` |
| `225636f` | chore: add MIT license file + README section (0.5.8) |
| `bc5395f` | feat: close to system tray — toggle + tray icon/menu (0.6.0) |
| `8f1219a` | feat: remember last window position across monitors (0.7.0) |
| `7552fed` | feat: sync CLI argument spec to rustingstrata 1.9.1 (0.8.0) |
| `71340f7` | fix: add breathing room to Run tab argument grid (0.8.1) |
| `10821ac` | feat: selectable accent color — Settings swatch picker (0.9.0) |
| `bf94310` | docs: README screenshot + record the clean 0.9.0 build |
| `36aa88b` | docs: README note — rename the engine to `rust.exe` |
| `9c4b607` | docs: name the shipped engine binary in the rename note |
| `8bf8b11` | feat: engine auto-discovery fallback — `rust.exe`, then `rustingstrata-windows-x86_64.exe` (0.9.1) |
| `c1569db` | feat: smooth dashboard graph curves — monotone cubic sparklines (0.10.0) |
| `f068560` | feat: animate dashboard graph updates — eased transitions between samples (0.10.0) |
| `9679786` | docs: README — Terminal tab renamed to Log tab (0.10.0) |
| `2dba125` | docs: README credits section for the original Rusting Strata repo (0.10.0, no version bump) |
| *(previous)* | feat: remember Run-tab section collapse state across restarts (0.11.0) |
| *(previous)* | fix: deref section key in `run_sections_open.get(*section)` (E0277) |
| `90aff85` | docs: record the clean 0.11.0 build |
| `e5ed599` | feat: run-tab section headings are click targets (0.11.1) |
| `1135bff` | fix: borrow Option<Response> for click check to avoid move error (E0382) |
| `3870efa` | fix screenshots |
| `8a5e8a4` | feat: status-bar RESET button — all command arguments to defaults (0.12.0) |
| `7b9b7a4` | fix: chain on_hover_text onto the response — it consumes self in egui 0.38 (E0382) |
| `3af2f7e` | feat: borderless RESET label — accent color on hover instead of a button frame (0.12.0) |
| `ab912fb` | docs: record the clean 0.12.0 build + user confirmation |
| `76d9890` | feat: sync CLI argument spec to rustingstrata 1.9.3 (0.13.0) |
| `8a7638e` | docs: record the clean 0.13.0 build + user confirmation |
| `aae9f9e` | feat: sync CLI argument spec to rustingstrata 1.9.8 (0.14.0) |
| *(this commit)* | feat: single-instance guard via Windows named mutex (0.15.0) |

(Hashes are listed once known; the newest row is always this commit, whose hash
cannot contain itself — see `git log --oneline -4`.)

**Version:** **0.15.0** (single-instance guard via Windows named mutex; second
launch exits and tries to restore/focus the existing window) committed
2027-01-02, awaiting the user's build + confirmation, untagged pending explicit
tag approval.
**0.14.0** (CLI argument spec synced to rustingstrata 1.9.8: new `--kv-codec`
in Serving, `--arena` tooltip refreshed) committed 2027-01-02 (`aae9f9e`),
awaiting the user's build + confirmation, untagged pending explicit tag
approval.
**0.13.0** (CLI argument spec synced to rustingstrata 1.9.3) committed
2026-12-31 (`76d9890`), **built and user-confirmed clean 2026-12-31** ("build
without any errors"), untagged pending explicit tag approval.
**0.12.0** (status-bar RESET button — arguments to defaults;
borderless label, accent on hover) committed 2026-12-30/31
(`8a5e8a4` + fixes `7b9b7a4`, `3af2f7e`), **built and user-confirmed
2026-12-31** ("result is as expected"), untagged pending explicit tag
approval. `0.11.1` (Run-tab section headings as click targets) committed
2026-12-29, awaiting the user's build + confirmation. `0.11.0` (Run-tab
section collapse state persistence) committed 2026-12-29, built clean.
`0.10.0`
(smooth dashboard graph interpolation) committed
2026-12-28, awaiting the user's build + confirmation. `0.9.1`
(engine auto-discovery fallback) committed 2026-12-28 (`8bf8b11`), untagged,
awaiting the user's build + confirmation. `0.9.0` (selectable
accent color) committed 2026-12-28 (`10821ac`), **built and user-confirmed
2026-12-28** ("build successful and everything is working"), untagged pending
explicit tag approval. `0.8.1`
(Run-tab argument grid spacing) committed 2026-12-27 (`71340f7`), untagged,
awaiting the user's build + confirmation. `0.8.0`
(CLI argument spec synced to rustingstrata 1.9.1) committed 2026-12-27
(`7552fed`), untagged, awaiting the user's build + confirmation.
`0.7.0` (window position persistence across monitors) committed 2026-12-26
(`8f1219a`), untagged, awaiting the user's build + confirmation.
`0.6.0` (close to system tray) committed 2026-12-26 (`bc5395f`), untagged,
awaiting the user's build + confirmation. `0.5.8` (MIT license)
committed 2026-12-25 (`225636f`), untagged, awaiting the user's build +
confirmation. `0.5.7` committed 2026-12-25,
**confirmed by the user's build** ("Perfectly working") and
**tagged `v0.5.7` on user approval** (annotated tag on the `docs: tag`
commit, matching v0.5.4). `0.5.6`
committed 2026-12-24, untagged (the user's build reported the VRAM graph
still wrong; root cause landed in 0.5.7); `0.5.5`
committed 2026-12-24, untagged (the user's build confirmed the units fix);
`v0.5.4` tagged 2026-12-24 (user-approved); `v0.4.0` tagged 2026-12-24
(user-approved);
`v0.2.1` (UI-fix pass) tagged 2026-12-22; `v0.2.0` (Impulse restyle) tagged
2026-12-20; `v0.1.0` on 2026-12-18.

**Workspace:** cleaned 2026-12-22 at the user's request. Deleted the gitignored
scratch `.tmp_img/` (session helper scripts, fetched egui sources, screenshot
copies — the originals stay in `build/debug_img/`) and `fonts/Exo_2/` (3.2 MB;
the GUI is Latin-only, see `assets/fonts/README.md`). `fonts/` now holds only
**Chakra Petch** + **JetBrains Mono**, the two families `src/fonts.rs`
registers. Kept: `build/ruststrata-ui.exe` (the user's build), `ref/impulse/`
(GPL-3.0 reference, research-only), `build/debug_img/` (the original
screenshots). `/.tmp_img/` stays in `.gitignore` as a guard for future scratch.
**Open:** the repo has **no committed `Cargo.lock`** (never tracked, not
ignored); the user will add one from their build sandbox for reproducible
 dependency versions.

## 0.15.0 — single-instance guard (2027-01-02)

User request: "Also right now it does not have a single instance check so,
basically we can launch multiple instances. Lets add that"

### What changed

- New `src/instance.rs`: `acquire(window_title) -> Option<InstanceGuard>`.
  - Windows implementation uses direct Win32 FFI (no new Cargo dependency):
    `CreateMutexW` creates the session-local named mutex
    `Local\RuststrataUI.SingleInstance`; `GetLastError() ==
    ERROR_ALREADY_EXISTS` detects a running instance.
  - The first instance keeps the mutex handle in an `InstanceGuard` for the
    lifetime of `main`; `Drop` closes it. The OS also releases it on crash, so
    there is no stale lock file.
  - A second launch closes its duplicate handle, calls `activate_existing` —
    `FindWindowW` on the current `RuststrataUI <version>` title, then
    `ShowWindow(SW_RESTORE)` if minimized or `ShowWindow(SW_SHOW)` otherwise
    (also restores a window hidden to the tray), followed by
    `SetForegroundWindow` — and exits via `Ok(())`. If no window is found, it
    shows a `MessageBoxW` "RuststrataUI is already running." notice.
  - Non-Windows builds get a no-op guard (project targets Windows x86_64).
- `src/main.rs`: added `mod instance`, hoisted
  `const APP_TITLE: &str = concat!("RuststrataUI ", env!("CARGO_PKG_VERSION"))`
  (used for both `.with_title(APP_TITLE)` and the instance check), and calls
  `instance::acquire(APP_TITLE)` first in `main` — before `Settings::load()`
  and before `eframe::run_native`.
- Docs: `Cargo.toml` 0.14.0 -> 0.15.0; `CHANGELOG.md` 0.15.0 entry added;
  `README.md` gained a Single instance feature bullet.

### Verification / notes

- Static review only (no-build rule): no dependencies or Cargo.toml
  dependency changes. Win32 declarations match kernel32/user32 signatures,
  wrapped in `unsafe extern "system"` blocks for edition 2024, with `unsafe`
  blocks around every call.
- Runtime check for the user's sandbox build: launch the app twice and confirm
  the second process exits while the first window is restored/focused; also
  test launching while the first window is minimized and while hidden by
  close-to-tray.
- Existing-window lookup uses the exact `RuststrataUI <version>` title: if a
  different-version build owns the mutex, the duplicate is still blocked but
  the window is not found and the fallback message box appears.

## 0.14.0 — CLI argument spec synced to rustingstrata 1.9.8 (2027-01-02)

User request: "lets sync cli flags with latest rusting strata version."

### What changed

- Source of truth: the root `rust.exe` reports **rustingstrata 1.9.8** (latest
  GitHub release `v1.9.8`, published 2027-01-02); previous sync 0.13.0 targeted
  1.9.3. `rust.exe serve --help` was re-read and the engine CLI definitions
  were diffed between tags `v1.9.3` and `v1.9.8`. No `serve` flags were removed.
- New option in `src/cli_spec.rs` (**Serving**):
  - `--kv-codec <FILE>` (`any_file` field): experimental Qwen4 shared KV cache
    codec (`.kvb`); CUDA or Vulkan, including local layer splits; one slot,
    text only. Requires `--model` and conflicts with `--router`.
- Updated existing option: `--arena` tooltip refreshed from the 1.9.8 help text
  (CUDA pin note; discrete-Vulkan, NemoChonk and HIP expert-placement notes).
- Module doc bumped to 1.9.8. Docs: `README.md` target version + spec note ->
  1.9.8, `AGENTS.md` CLI-surface note -> 1.9.8; `Cargo.toml` 0.13.0 -> 0.14.0;
  `CHANGELOG.md` 0.14.0 entry added.

### Verification / notes

- Static review only (no-build rule): `--kv-codec` uses the existing `any_file`
  constructor inside the existing Serving section, so the spec-driven Run tab
  and argv builder pick it up with no `app.rs` changes.
- Other 1.9.3..1.9.8 CLI changes (`--audio` on `chat`/`generate`, updated
  `--video` help, the new `voice` command) are outside the fixed `serve`
  command the GUI drives and were not added.
- `--kv-codec`'s requires/conflicts constraints are documented in its tooltip;
  the spec has no dependency/conflict validation, so argv building still passes
  whatever the user enters (same as existing `--host-share` / `--arena` notes).
- Telemetry parsers were **not** changed: they still target the 1.8.5-verified
  log formats and await live verification against a real GGUF.
- Known limitation unchanged: bare `--mtp` / `--preserve-thinking` (optional
  values) still cannot be expressed as bare flags — explicit values only.

## 0.13.0 — CLI argument spec synced to rustingstrata 1.9.3 (2026-12-31)

User request: "lets update cli flags with latest 'rust.exe' release."

### What changed

- Source of truth: the root `rust.exe` reports **rustingstrata 1.9.3**
  (previous sync, 0.8.0, targeted 1.9.1); `rust.exe serve --help` was
  re-read and `src/cli_spec.rs` re-synced. No 1.9.1 flags were removed.
- New options in `src/cli_spec.rs`:
  - **Hardware** — `--watchdog` (flag: RAM watchdog + working-set governor,
    opt-in SSD-wear protection), `--resident-layers <N>` (number: dense layer
    streaming — first N layers stay in VRAM, rest stream from host RAM),
    `--weight-stream <sync|async>` (dropdown).
  - **Context & cache** — `--kv-stream` (flag: page/stream the KV cache
    between host RAM and VRAM), `--kv-resident-mib` and
    `--kv-resident-mib-decode` (numbers: paged-pool resident VRAM budgets),
    `--kv-stream-mtp` (flag: page the MTP draft head's KV too),
    `--ctx-checkpoints <N>` (number: context checkpoints per slot for
    recurrent-layer models, default 8) and `--checkpoint-min-step <N>`
    (number: minimum checkpoint spacing, default 4096).
- Updated existing options:
  - `--backend` dropdown gained **metal** (cuda, vulkan, hip, metal); help
    refreshed (default: Metal on macOS, otherwise CUDA then Vulkan).
  - `KV_OPTIONS` gained **f32** (the 1.9.3 `--k`/`--v` list is f16, f32, q8,
    q5, q4, q2, turbo4, turbo3, turbo2); the `--kv` hint now names f32 as the
    CPU default.
  - Tooltips refreshed from the 1.9.3 help text (module doc bumped to 1.9.3).
- Docs: `README.md` target version → 1.9.3, `AGENTS.md` CLI-surface note →
  1.9.3; `Cargo.toml` 0.12.0 → 0.13.0; `CHANGELOG.md` 0.13.0 entry added.

### Verification / notes

- Static review only (no-build rule): the new rows use existing constructors
  (`flag` / `number` / `enum_`) and the section names already in `SECTIONS`,
  so no new sections or match arms are needed; the Run tab and argv builder
  are spec-driven and pick the new options up automatically.
- Telemetry parsers were **not** changed: they still target the 1.8.5-verified
  log formats and wait for a live 1.9.3 run to re-verify (per AGENTS.md the
  spec + parsers move together; a live serve run against a real GGUF is the
  pending step).
- Known limitation unchanged: bare `--mtp` / `--preserve-thinking` (optional
  values) still cannot be expressed as bare flags — explicit values only.

### Build confirmation (2026-12-31)

The user built 0.13.0 in their sandbox — **clean build, no errors**
("version 0.13.0 build without any errors"). 0.13.0 is untagged pending
explicit tag approval per the release convention.

## 0.12.0 — status-bar RESET button (2026-12-30)

User request: a reset button in the bottom status bar, right side beside the
branding, resetting all commands to defaults ("a clean slate"). Scope was
clarified with the user: **arguments only** — logs, dashboard history, accent,
window geometry and tray toggle stay untouched.

### What changed

- `src/app.rs`:
  - New `reset_arguments()`: clears every per-command argument map in
    `App.values` (empty map = `ArgValue::Default` = no flag passed = engine
    default), calls `persist_settings()` immediately so the reset survives a
    restart, and reports "arguments reset to defaults" in the status line +
    Log tab.
  - `render_status_bar`: a small outlined `RESET` button (same visual language
    as the top-bar STOP outline — `theme::meta` text, `frame(true)`,
    `STROKE_2` hairline, zero corner radius, 58×20 min size) added inside the
    existing `right_to_left` layout **after** the branding label, so it sits
    immediately to the left of `ruststrataui vX.Y.Z`. Tooltip via
    `Response::on_hover_text` ("Reset all command arguments to defaults").
- `Cargo.toml` 0.11.1 → 0.12.0; `CHANGELOG.md` `[0.12.0]` entry.

### Verification (no-build rule)

- Static review only: `Button::{new, frame, stroke, corner_radius, min_size}`
  and `Response::on_hover_text` (impl Into<WidgetText>) are all patterns
  already used elsewhere in this file; `theme::meta` returns `RichText`, which
  `Button::new` accepts. No new imports, no borrow conflicts (the button is
  created inside the status-bar closure that already holds `&mut self`).
- Visual placement (button left of the branding, 30px strip fit) unverified
  here — the user's build will confirm.

- Build finding (user build, 2026-12-31): `E0382` at `src/app.rs:730` —
  egui 0.38.1's `Response::on_hover_text` takes `self` **by value**
  (`pub fn on_hover_text(self, …) -> Self`), not `&mut self` as older
  versions did, so the separate `resp.on_hover_text(…)` statement moved
  `resp` before `resp.clicked()`. Fixed by chaining the call onto
  `ui.add(...)`: `let resp = ui.add(button).on_hover_text(…);` then
  `resp.clicked()`. The 0.9.0 HANDOFF note ("takes `impl Into<WidgetText>`")
  was accurate about the argument but silent about the receiver; the by-value
  receiver is now recorded here. Awaiting the user's rebuild.

### Restyle pass (2026-12-31, user request)

The user asked to drop the border and have the RESET label turn the **accent
color on hover** instead. A `Button` widget's text color is fixed at
creation, so it cannot react to hover; the button was replaced with
**borderless allocated text** using the same allocate-and-paint pattern as
`nav_row`: `allocate_exact_size(58×20, Sense::click)` → `resp.hovered()`
picks `accent.base` vs `TEXT_2` → `painter::text` centered in the rect
(JetBrains Mono Medium 11, matching the `meta` role font). The tooltip
(`on_hover_text`, chained by value per the finding above) and the
`reset_arguments()` click behavior are unchanged. New `fonts` import in
`src/app.rs`.

**Build confirmation (2026-12-31):** the user rebuilt and confirmed the
borderless accent-on-hover RESET label renders and behaves "as expected".
0.12.0 is untagged pending explicit tag approval per the release convention.

## 0.11.0 — remember Run-tab section collapse state (2026-12-29)

User request: remember the expand/collapse state of the Run tab's collapsible
sections (Model, Control vectors, Hardware, …). Egui's memory already carried
the state within a session (no storage backend, so it was lost on exit); the
gap was across restarts.

### What changed

- `src/settings.rs`: new `Settings` field
  `#[serde(default)] run_sections_open: BTreeMap<String, bool>` (section name →
  open). `#[serde(default)]` keeps older settings files loadable, matching the
  existing pattern (`window_size`, `close_to_tray`, `accent`).
- `src/app.rs` `render_run_tab`: the sections switched from
  `egui::CollapsingHeader::new(...).default_open(...)` to
  `egui::collapsing_header::CollapsingState::load_with_default_open(ctx, id, …)`
  + `show_header` + `HeaderResponse::body`, with
  `id = ui.make_persistent_id(("run_section", *section))` (distinct from the
  inner `egui::Grid::new(*section)` id namespace). Default open state is the
  saved value if present, else the old built-in default (Model and Hardware
  open). After rendering each section, the current `is_open()` is written back
  into `settings.run_sections_open` and `mark_settings_dirty` fires only when
  it changed — so the existing 500 ms debounce writes `settings.json`.
- API verified against the egui 0.38.1 crate source (docs.rs has no 0.38.x
  builds): `CollapsingState::{load, load_with_default_open, store(&self, ctx),
  is_open}`, `show_header` → `HeaderResponse::{is_open, body}`, and
  `show_body_*` stores the state to egui memory itself. `CollapsingState` is
  not re-exported at the egui root; it lives at
  `egui::collapsing_header::CollapsingState`.
- `Cargo.toml` 0.10.0 → 0.11.0; `CHANGELOG.md` `[0.11.0]` entry.

### Verification (no-build rule)

- Static review only: borrow split checked by inspection (the `saved` lookup
  copies out before the body closure mutably borrows `self`; `header` is
  consumed by `.body()` before `self.settings` is mutated). Visual output
  should be identical — `show_header` renders the same default toggle icon +
  header content as `CollapsingHeader`.
- Behaviour unverified here — the user's build will confirm (toggle a section,
  restart, state should persist).

### Build finding (2026-12-29)

The user's build reported one error, `E0277` at `src/app.rs:742`:
`BTreeMap<String, bool>::get` requires `String: Borrow<Q>` where `Q` is the
lookup key; `section` in the `for section in cli_spec::SECTIONS` loop is
`&&str`, so `get(section)` asked for `String: Borrow<&str>` (unimplemented).
Fixed by passing `get(*section)` (`&str`, which `String` borrows as `str`).
CHANGELOG `[0.11.0]` gained a **Fixed** entry. The user's rebuild on
2026-12-29 was **clean — no errors** ("Build without errors"). 0.11.0 remains
untagged, awaiting explicit tag approval and confirmation that the collapse
state persists across restarts.

## 0.10.0 — smooth dashboard graph updates (2026-12-28)

User first asked for "smooth graph interpolations in the dashboard section"
plus an app icon, then clarified: the complaint was that graph line updates
were instant ("changing suddenly which looked like lagging"), so the desired
behaviour is a smooth **temporal** transition between the old and new sample
state, not (only) a curved line shape. The app-icon request was withdrawn:
"on a second thought skip the app icon leave it as it is."

### What changed

- `src/app.rs`:
  - New `SeriesMotion` state per dashboard chart (Speed, GPU, VRAM, CPU,
    System RAM) held in `App.dash_motions: [SeriesMotion; 5]`.
  - `render_dashboard` is now `&mut self`: it feeds each chart's raw history
    + scale into `SeriesMotion::update`, which normalises to `0..=1` and
    detects new data. On change it captures the currently displayed curve as
    `from`, stores the new normalised curve as `to`, and eases with an
    ease-out cubic over `GRAPH_ANIM = 400 ms` (restarting from the current
    in-flight curve if another update arrives mid-transition). While animating
    it calls `ctx.request_repaint()` for each frame; the 1 Hz sampler's next
    tick comes through the existing poll repaint path.
  - `blend_curves(from, to, t)` interpolates across normalised x: each point
    of `to` samples `from` at the same chart position and lerps toward `to`,
    so a growing history (left start) or a sliding 240-sample history morphs
    smoothly; because values are normalised per state, an observed-maximum /
    scale change glides instead of snapping.
  - `normalize_series` centralises the old fixed-scale/observed-max math;
    `DashCard` now carries already-normalised `series` and no `scale` field.
  - The geometric look from the first 0.10.0 commit is kept: `sparkline`
    draws the curve and area fill with a monotone cubic Hermite spline
    (`monotone_tangents`, Fritsch–Carlson) instead of straight segments.
  - `render_dashboard` normalises memory cards against VRAM/RAM total and
    activity cards against observed max, same as before.
- `Cargo.toml` 0.9.1 → 0.10.0; `CHANGELOG.md` `[0.10.0]` entry updated to
  cover both the eased update and the curved stroke.
- `README.md`: the feature list now calls the **Terminal tab** the **Log tab**
  (matching the 0.5.1 rename) and drops the removed interactive `chat` stdin
  box note, describing the actual toolbar (autoscroll toggle, line count,
  Clear button). Docs follow-up (user request): a **Credits** section above
  License attributing the engine to the original Rusting Strata repo
  (https://github.com/RustingStudio/RustingStrata). The version bump to
  0.10.1 was **reverted** — README-only tweaks ride under 0.10.0 instead,
  per the user's preference.

### Verification (no-build rule)

- Static review only: disjoint field borrows in `render_dashboard` (`gpu`
  from `sys_sample`, mutations of `dash_motions`), array init via
  `std::array::from_fn`, closure captures in `sparkline`/`blend_curves` and
  `egui::Context::{clone, request_repaint}` usage checked by inspection.
- The animation timing/feel is unverified here — the user's build will
  confirm.

## 0.9.0 — selectable accent color (2026-12-28)

User request with a reference screenshot: a Settings row labeled COLOR /
ACCENT (hint "Highlights selections and active controls") with a row of six
circular swatches (violet, cyan, orange, green, pink, lime) and a ring around
the selected one — replacing the hard-coded lime accent.

### What changed

- `src/theme.rs`: the fixed `color::ACCENT*` / `CHART_AREA` constants are
  gone, replaced by a runtime accent system:
  - `DEFAULT_BASE` (lime `#C6FF3D`) + `ACCENT_OPTIONS`: six `(name, base)`
    pairs in swatch order — Violet `#8A7BFF`, Cyan `#3DD6FF`, Orange
    `#FF9A3D`, Green `#3DFF8A` (bright spring green, distinct from the
    SUCCESS tone `#4AC777`), Pink `#FF5CA5`, Lime.
  - `Accent` palette struct (`base` / `hover` / `soft` / `edge` / `fg` /
    `chart_area`); `from_base` derives the washes with the same alphas the
    old lime tokens used (`soft` 0x2e, `edge` 0x5c, `chart_area` 0x26) and
    lightens hover 15% toward white. `fg` is black for every hue — the
    darkest, violet, still measures ≈6:1 against black.
  - `resolve(name)` (trimmed, case-insensitive; empty/unknown → lime) and
    `set_accent(ctx, accent)` (updates `visuals.hyperlink_color`).
  - `tag()` now takes the accent color as a parameter (dead-code helper; it
    referenced the removed constant). `apply()` sets the default lime link
    color; callers override with `set_accent` after `apply`.
- `src/settings.rs`: new `accent: String` field (`#[serde(default)]` — older
  settings files load empty → lime).
- `src/app.rs`:
  - `App.accent: theme::Accent`, resolved from `settings.accent` in
    `App::new` (before `settings` is moved). `App::logic` calls
    `theme::set_accent` right after the once-only `theme::apply`, so the
    saved hue wins over the creator's default link color.
  - Runtime palette wired into every former constant use: brand dot, START
    fill/fg, selected-nav marker, RUNNING status dot, `theme_checkbox`
    (fill + check mark) and `sparkline` (curve, dot, area fill) — the three
    free functions gained an `accent` parameter.
  - Settings tab: new framed **Color / Accent** section (between System tray
    and Presets) with the hint line and a row of `accent_swatch` circles
    (16px fill, detached 1.5px ring on the selected hue, name tooltip). A
    click updates `settings.accent`, re-derives the palette, applies it to
    the visuals and marks settings dirty (existing debounce save path).
- `Cargo.toml` 0.8.1 → 0.9.0; `CHANGELOG.md` entry added.

### Verification (no-build rule)

- egui 0.38.1 checked on docs.rs: `Painter::circle_stroke(center, radius,
  stroke)` takes **no** `StrokeKind` argument (`rect_stroke` does);
  `Ui::allocate_painter` returns `(Response, Painter)`;
  `Response::on_hover_text` takes `impl Into<WidgetText>`;
  `Color32::{BLACK, from_rgba_unmultiplied, r/g/b}` all exist.
- Static grep: no `color::ACCENT*` / `CHART_AREA` references remain; all
  three `theme_checkbox` and the `dash_card` / `sparkline` call sites pass
  the accent; `render_arg` (`&mut self`) and `render_dashboard` (`&self`)
  both have `self.accent` in scope at their call sites.
- Visual result (ring placement, swatch spacing) unverified here — the
  user's build will confirm.

### Build confirmation

2026-12-28: the user built 0.9.0 in their sandbox — **clean build, everything
working** ("build successful and everything is working"); their screenshot
shows the orange accent applied across the shell (brand dot, START button,
selected-row marker). The user also placed three tab screenshots in
`assets/screenshots/` (`rust-interface.png` — Run tab, `rust-dashboard.png`,
`rust-settings.png`); the Run-tab shot is embedded at the top of `README.md`.
The tag awaits explicit approval per the release convention.

Docs follow-up (same day): the README's **Building** section now spells out
that the downloaded rustingstrata executable — released as
`rustingstrata-windows-x86_64.exe` — must be **renamed to `rust.exe`** (the
GUI's default engine lookup, with an empty Settings path, expects that
filename next to the GUI exe); keeping another filename works via
**Settings → Engine (rust.exe) → Path**.

## 0.8.1 — Run-tab argument grid spacing (2026-12-27)

User feedback with a screenshot of the Model section: the entry fields/options
are too close to the option labels. `src/app.rs` `render_run_tab`'s two-column
`Grid` spacing changed from `[12.0, 8.0]` to `[20.0, 12.0]` points, adding
horizontal room between the label and its field and a slightly taller vertical
gap between rows. Version 0.8.0 → 0.8.1; `CHANGELOG.md` entry added.
Unverified visually here (no-build rule); the user's build will confirm.

## 0.8.0 — CLI argument spec synced to rustingstrata 1.9.1 (2026-12-27)

User request: "let update the cli args/flags with latest version. you can
find the 'rust.exe' in root of project."

### What changed

- Source of truth: the root `rust.exe` reports **rustingstrata 1.9.1**;
  `rust.exe serve --help` and `rust.exe chat --help` were re-read and
  `src/cli_spec.rs` re-transcribed. No 1.8.5 flags were removed.
- New options in `src/cli_spec.rs`:
  - **Model** — `--ple-rows <auto|ram|disk>` (dropdown).
  - **New "Control vectors" section** — `--control-vector <FILE>` (GGUF file
    picker, repeatable with `;`), `--control-vector-scaled <FILE:SCALE>`
    (repeatable text), `--control-vector-layer-range <FIRST> <LAST>` (pair),
    `--cvec-mode <add|project>` (dropdown), `--cvec-dir <per-layer|single:N>`
    (text), `--cvec-off` (flag).
  - **Hardware** — `--llama-numerics` (flag), `--verbose` (flag),
    `--fixed-experts` (flag), `--tail-skip <R>` (number).
  - **Context & cache** — `--kv-host <all|N>` (text).
- Updated existing options:
  - `KV_OPTIONS` now includes `q5` (the 1.9.1 `--k`/`--v` possible-values
    list is f16, q8, q5, q4, q2, turbo4, turbo3, turbo2).
  - `--kv` changed from a fixed dropdown to a free-text field so K-V pairs
    such as `f16-q8` can be entered (the 1.9.1 help documents pairs).
  - `--reasoning-effort` changed from a fixed dropdown to free text so the
    new numeric form (`0`..`0.99`, Inkling 2) is accepted alongside the named
    levels.
  - All tooltips refreshed from the 1.9.1 help (new defaults: `--ctx` 4096,
    `--max-waiting` no limit, `--max-body` 8 MiB, `--dry-base` 1.75,
    `--dry-allowed-length` 2, `--status-interval` 500ms; updated `--ple`,
    `--arena`, `--prompt-cache`, `--router`, `--api-keys`, `--mcp`,
    `--slot-save-path`, etc.).
- Two-token option support: `ArgSpec` gained `arity: usize` (1 everywhere
  except `pair()` → 2), `build_argv` splits an `arity > 1` value on
  whitespace so `--control-vector-layer-range` emits
  `--control-vector-layer-range FIRST LAST` (preset files round-trip
  `control-vector-layer-range = FIRST LAST` unchanged). `app.rs` shows the
  hint `FIRST LAST` for such fields.
- Docs: module doc, `AGENTS.md` CLI-surface note and `README.md` target
  version moved to 1.9.1; `Cargo.toml` 0.7.0 → 0.8.0; `CHANGELOG.md` 0.8.0
  entry added.

### Verification / notes

- Static review only (no-build rule). New code paths mirror the existing
  constructors/match arms; `ArgSpec` literals all updated with `arity`.
- Telemetry parsers were **not** changed: they still target the 1.8.5-verified
  log formats and wait for a live 1.9.1 run to re-verify.
- Known limitation unchanged: bare `--mtp` (optional value) still cannot be
  expressed; `--think` / `--preserve-thinking` remain true/false dropdowns
  (explicit values only). Both remain documented in README/help.
- `README.md` still describes some pre-0.5 UI features (stdin box, raw
  metrics); left untouched as out of scope for this pass.

## 0.7.0 — remember window position across monitors (2026-12-26)

User request: "add the ability to remember last position, account for multiple
monitors too."

### What changed

- `src/settings.rs`: new `WindowPosition { x: i32, y: i32, scale_factor: f32 }`
  struct and `Settings.window_position: Option<WindowPosition>` field with
  `#[serde(default)]` (older settings files without it load unchanged).
  Position is the outer (frame/titlebar) top-left in physical pixels plus the
  capture-time scale factor, matching egui-winit's `WindowGeometry` scheme:
  physical pixels are unambiguous across mixed-DPI monitors, and macOS divides
  by the saved scale to recover logical points.
- `src/window.rs` (new): `restore_saved_position(window, saved, window_size,
  zoom)` applies the saved spot to the hidden winit window from the eframe app
  creator, before the first frame is shown:
  - builds `MonitorRect`s from `window.available_monitors()` (`position`,
    `size`, `scale_factor`; negative coordinates supported);
  - if the saved top-left lies on any currently connected monitor, restores
    the exact saved position (preserves intentional partial overhangs and
    positions on secondary monitors);
  - otherwise picks the monitor with the largest overlap with the estimated
    outer window rect (falling back to the primary monitor), clamps the window
    fully inside that monitor, and applies it — a disconnected monitor can
    never strand the window off-screen;
  - applies physical coordinates directly on Windows/Linux
    (`PhysicalPosition`), logical on macOS (`LogicalPosition` using the saved
    scale). This avoids `ViewportBuilder::with_position`'s mixed-DPI bug:
    winit converts builder points using the creation monitor's scale factor,
    which may differ from the monitor the window was saved on.
- `src/main.rs`: `mod window;`; captures `settings.window_position` before the
  app-creator closure (struct is `Copy`), and inside the creator calls
  `window::restore_saved_position` via `cc.winit_window()` (the root window is
  created hidden and only shown after the first paint, so the move lands
  before it is visible). `persist_window: false` still keeps eframe's own
  window persistence out of the picture.
- `src/app.rs`: `capture_window_size` became `capture_window_geometry`; while
  the window is normal (skips maximized/fullscreen/minimized), it captures
  both inner size in egui points and `win.outer_position()` + `scale_factor()`
  into `WindowPosition`, marking settings dirty once when either changed (same
  ~0.5 s debounce + `on_exit` flush as before). Settings tab hint now says
  window size and position are saved.
- `Cargo.toml`: direct `winit = { version = "0.30", default-features = false,
  features = ["rwh_06"] }` dependency (same window/monitor API types eframe
  0.38 already uses transitively; needed to name `PhysicalPosition` /
  `LogicalPosition` and call `set_outer_position` on the window). Version
  0.6.0 → 0.7.0.
- `CHANGELOG.md` + `README.md`: 0.7.0 entry, feature/layout notes.

### API verification (no-build rule, against upstream sources)

- eframe 0.38.1 `epi.rs`: `CreationContext::winit_window() ->
  Option<&Arc<winit::window::Window>>` is public; root window is created with
  `.with_visible(false)` in `wgpu_integration::create_window` and shown in
  `EpiIntegration::post_rendering` after the first frame, so app-creator
  placement is pre-show. `egui::Context::zoom_factor()` is public and used by
  eframe itself.
- eframe 0.38.1 Cargo workspace pins `winit = "0.30.13"`; winit 0.30 docs:
  `Window::{outer_position, outer_size, inner_size, scale_factor,
  set_outer_position, available_monitors, primary_monitor}`,
  `MonitorHandle::{position, size, scale_factor}`, `PhysicalPosition::new`,
  `LogicalPosition::new`; `set_outer_position<P: Into<Position>>`.
- egui-winit 0.38.1 `window_settings.rs`: the physical-pixels + saved-scale
  storage pattern and the comment that on Windows winit converts
  `ViewportBuilder::with_position` points using the creation monitor's scale
  factor (why placement is applied after creation with physical coordinates).

### Safety / behavior notes

- Unverified at runtime (no-build rule): mixed-DPI restore on a secondary
  monitor, negative-coordinate monitors, reconnect behaviour after a display
  is unplugged, and macOS logical conversion. Target platform is Windows.
- A corrupt/huge saved position is harmless: on every non-Mac platform it is
  clamped into a current monitor before being handed to winit (and final i64
  → i32 conversion is clamped); invalid scale factors fall back to 1.0.
- Existing 0.3.0 note about restored size larger than the monitor still
  applies to size only; position now always lands on a connected monitor.
- `window_size` format is unchanged; `window_position` is additive.

## 0.6.0 — close to system tray (2026-12-26)

User request: add a close-to-system-tray feature with a toggle in Settings,
using the supplied image (`assets/rust.png`, 32×32 8-bit RGBA) as the tray
icon.

### What changed

- `src/settings.rs`: new `close_to_tray: bool` field with `#[serde(default)]`
  (off by default; older settings files without it load as off).
- `src/tray.rs` (new): runtime PNG decode of `assets/rust.png` via `png` 0.18
  (`Decoder::new` → `read_info` → `output_buffer_size` → `next_frame`), then
  `Icon::from_rgba` + `tray_icon::TrayIconBuilder`: Show RuststrataUI / Quit
  menu (`muda` 0.22 via `tray_icon::menu`), tooltip "RuststrataUI",
  `menu_on_left_click(false)` so left click restores while right click opens
  the menu. Global `TrayIconEvent` and `MenuEvent` handlers forward actions
  through a crossbeam channel and call `egui::Context::request_repaint()` so a
  hidden window still wakes for a logic pass. `Tray` wraps the `TrayIcon`
  handle (dropping it removes the icon); it is `Rc`-backed and lives on the
  main thread in `App`.
- `src/app.rs`:
  - `App::new(settings, &cc.egui_ctx)` registers the tray handlers once
    (`TrayIconEvent::set_event_handler` is `OnceLock`-backed, so it must only
    be set once per process) and owns the tray state: `tray`,
    `tray_rx`, `tray_failed`, `quitting`.
  - `logic()` calls `sync_tray()` (build the icon when the toggle is on and
    no icon exists; drop it when the toggle is off), `poll_tray()` (Show →
    `Minimized(false)`, `Visible(true)`, `Focus`; Quit → set `quitting` and
    send `ViewportCommand::Close`), and `handle_close_request()` (when
    `ctx.input(|i| i.viewport().close_requested())`, toggle on, not quitting
    and the tray icon exists → `CancelClose` + `Visible(false)`).
  - Settings tab: new framed **System tray** section with a
    `theme_checkbox` "Close to system tray", hint text, and
    `mark_settings_dirty` on change (persisted through the existing debounce
    + `on_exit` path). Toggling on resets `tray_failed` so icon creation is
    retried.
- `src/main.rs`: declares `mod tray;` and passes `&cc.egui_ctx` to
  `App::new`.
- `Cargo.toml`: `tray-icon = "0.29"` and `png = "0.18"` added; version
  0.5.8 → 0.6.0.
- `assets/rust.png`: committed (user-supplied tray icon); embedded with
  `include_bytes!`.

### API verification (no-build rule, against upstream sources)

- `tray-icon` 0.29.0 source: `TrayIconBuilder::{new, with_menu, with_icon,
  with_tooltip, with_menu_on_left_click, with_menu_on_right_click, build}`;
  `with_menu` takes `Box<dyn menu::ContextMenu>` and the Windows backend
  stores the menu; `Icon::from_rgba(Vec<u8>, u32, u32)`; `TrayIconEvent`
  (`Click`, Windows-only `DoubleClick`, `#[non_exhaustive]`);
  `TrayIconEvent::set_event_handler` is `OnceLock`-based (one handler per
  process). `tray-icon` default `libappindicator` feature is target-gated to
  Linux/BSD, and on Windows the crate's own `png` dep is absent (hence the
  explicit `png` dependency).
- `muda` 0.22.0 source: `MenuItem::with_id(Into<MenuId>, text, enabled,
  Option<Accelerator>)`; `Menu::with_items(&[&dyn IsMenuItem])`;
  `MenuId(pub String)`; `MenuEvent { id }`; `MenuEventHandler = Arc<dyn
  Fn(MenuEvent) + Send + Sync>`; `MenuEvent::set_event_handler(Option<...>)`.
- `png` 0.18.1 docs: `Decoder::new(Read)`, `read_info()`,
  `Reader::output_buffer_size() -> Option<usize>`, `next_frame(&mut [u8]) ->
  Result<OutputInfo, DecodingError>`, `OutputInfo { width, height,
  color_type, bit_depth, .. }`, `ColorType::Rgba`, `BitDepth::Eight`.
- egui/eframe 0.38.1 source: `InputState::viewport() -> &ViewportInfo`,
  `ViewportInfo::close_requested()` (`events.contains(Close)`);
  `ViewportCommand::{Close, CancelClose, Visible(bool), Focus,
  Minimized(bool)}`; eframe's `epi_integration` checks `CancelClose` in both
  the full `run_ui` pass and the logic-only pass, applies `Visible` via
  `window.set_visible`, and hidden windows run `update_logic_only` on
  repaint, which allows `App::logic` to drain tray actions while hidden.

### Safety / behavior notes

- Hiding only happens when the tray icon actually exists; if `tray::create`
  fails (error logged to the Log tab + status line), closing exits normally
  instead of hiding an unreachable window.
- Tray Quit sets `quitting = true` before sending `Close` so the resulting
  close request bypasses the close-to-tray guard and the app exits.
- The toggle being off drops the `TrayIcon` (removing it) and keeps normal
  close-to-quit behavior; the global handlers stay registered and just are
  not fired without an icon.
- **Unverified at runtime:** actual Windows tray icon rendering/click
  behavior, hidden-window repaint wakeups from tray events, and the
  interaction with eframe's invisible-window throttle need the user's build
  test. Watch for: tray icon not appearing (check Log tab for
  `tray icon unavailable`), left-click not restoring, hidden window not
  waking, or Quit not exiting.

## 0.5.8 — MIT license file (2026-12-25)

User request: "lets add a MIT license." `Cargo.toml` has carried
`license = "MIT"` since the initial scaffold (`5620464`), but the repository
never held the license text — the declaration pointed at nothing. The pass
fills the gap without touching code:

- `LICENSE` (new): standard MIT text, "Copyright (c) 2026 akshayalix" (the
  git author identity, per `git config user.name`).
- `README.md`: a `## License` section pointing at the file.
- `Cargo.toml`: version 0.5.7 → 0.5.8 only; the `license` field was already
  correct, so no packaging metadata change beyond the version.

Version 0.5.7 → 0.5.8; `CHANGELOG.md` entry added. Verification here is
static review only (no builds in this workspace, per AGENTS.md); awaiting the
user's build. The tag awaits the user's approval per the release convention.

## 0.5.7 — nvidia-smi column mapping (2026-12-25)

User report after the 0.5.6 build (second dashboard screenshot, engine
loaded on an RTX 3060): the VRAM card still read **0.0 / 11.2 GiB** with
sub-line "9 / 11442 MiB" and its sparkline flat at the bottom, while the GPU
card read **12288 %** with its sparkline pinned at the top; the CPU / System
RAM / Model cards looked right. The user offered two options: keep fixing,
or remove the dashboard section and its code. The screenshot itself named
the cause — a **column rotation** in `nvidia_smi_samples()`.

The query is `--query-gpu=name,utilization.gpu,memory.used,memory.total`, so
a csv row is `name, util, used, total` — the function's own comment shows the
shape (`"NVIDIA GeForce RTX 3060, 37, 247, 12288"`). The parser wrote the
columns into rotated slots:

| csv field | real meaning | slot it landed in |
|---|---|---|
| `f[1]` | utilization % | `used_mib` |
| `f[2]` | `memory.used` MiB | `total_mib` |
| `f[3]` | `memory.total` MiB | `usage_pct` |

Plugging the engine's live row (`NVIDIA GeForce RTX 3060, 9, 11442, 12288`)
through that rotation reproduces every wrong number: GPU % = 12288 (card
total as a percent), VRAM figure 9 / 1024 = "0.0" GiB, sub-line "9 / 11442
MiB" (utilization as used, the engine's real allocation as total), VRAM
sparkline ≈0 against an 11442 MiB scale (flat bottom), GPU sparkline
constant 12288 on observed-max scaling (pinned top). The 0.5.6 nvidia-smi
path was working all along; only the field assignment was rotated.

### What changed

- `src/sysstats.rs`: `nvidia_smi_samples()` assigns `f[1]` → `usage_pct`,
  `f[2]` → `used_mib`, `f[3]` → `total_mib`, matching `SMI_QUERY`'s column
  order; the inline comment now spells the row shape out so the rotation
  cannot silently return.
- No changes in `app.rs`: the VRAM / GPU cards, both sparklines, the card
  sub-line and the status-bar `vram u/t MiB` readout consume `GpuSample` by
  name and follow automatically. With correct slots the VRAM sparkline's
  scale (`total_mib`) and its fill (`used_mib`) finally agree: a live curve
  near the top while the model is resident, dropping on stop.

Version 0.5.6 → 0.5.7; `CHANGELOG.md` entry added. Verification here is
static review only (no builds in this workspace, per AGENTS.md); the user's
build then **confirmed the fix in the field on 2026-12-25** ("Perfectly
working") — VRAM / GPU cards, sparklines and the status-bar readout all
track the engine live. Option 2 (remove the dashboard section) is off the
table unless raised again. The user approved the release the same day, so
`v0.5.7` is tagged (annotated, on the `docs: tag` commit, matching v0.5.4).

## 0.5.6 — live VRAM read via nvidia-smi (2026-12-24)

User report after the 0.5.5 build: the VRAM card's figure is correctly scaled
(0.2 / 11.8 GiB, 235 / 12113 MiB on the RTX 3060) but **stuck at 0.2 in every
state** — idle, serve running, generating — while Task Manager's "Dedicated GPU
memory" and nvidia-smi showed the engine's real allocations. The card sub-line
showed the sysinfo fallback ("235 / 12113 MiB"), and the Log tab contained
**no** "MB of VRAM free" lines at all, so the telemetry path never fed it.

Diagnosis (static, per AGENTS.md): sysinfo 0.40's Windows backend re-queries
`IDXGIAdapter3::QueryVideoMemoryInfo(0, LOCAL).CurrentUsage` on every
`Gpus::refresh()` (checked `src/windows/gpu.rs` + `src/common/gpu.rs` on
docs.rs — no cache between refreshes), and our sampler refreshes the GPU every
5 s and drains samples every `logic()` pass with an 80 ms repaint cadence, so
neither the crate nor the app freezes by design; the pinned value is therefore
a per-process DXGI read anomaly on this machine (NVML, which nvidia-smi and
Task Manager use, moves). Rather than fight it, the sampler asks NVML first.

### What changed

- `src/sysstats.rs`: new `nvidia_smi_samples()` — spawns
  `nvidia-smi --query-gpu=name,utilization.gpu,memory.used,memory.total
  --format=csv,noheader,nounits` (`CREATE_NO_WINDOW` on Windows) and parses the
  csv rows into `GpuSample`s (MiB + percent). The 1 Hz sampler refreshes that
  query on the same ~5 s cadence as the old GPU refresh and uses it while it
  succeeds; `None` (tool absent / failing / non-NVIDIA) falls back to the
  existing sysinfo `Gpus` path untouched. GPU % (`usage_pct`) rides the same
  source, so the GPU card goes live too.
- No changes in `app.rs`: the VRAM / GPU cards, the VRAM sparkline + scale,
  the card sub-line and the status-bar `vram u/t MiB` readout all consume
  `GpuSample`, so they all follow automatically.

Version 0.5.5 → 0.5.6; `CHANGELOG.md` entry added. Verification here is static
review only (no builds in this workspace, per AGENTS.md); awaiting the user's
build.

**Open / follow-ups:** rustingstrata `serve` emitted no "MB of VRAM free" line
in the field, so `telemetry.rs`'s VRAM parser stays dormant — per AGENTS.md,
re-verify the log formats against the newer engine release and wire the parser
back up if the line exists under a new shape.

## 0.5.5 — VRAM units + memory-card chart scale (2026-12-24)

User screenshot (dashboard): the VRAM card read **235.6 / 12113.0 GiB** with
the sub-line "241208 / 12403712 MiB" on an **NVIDIA GeForce RTX 3060** (12 GB),
and its sparkline was a solid accent-tinted block pinned to the chart top while
the GPU / CPU / System-RAM charts looked right. Two independent defects:

1. **Units — a 1024× inflation.** `sysinfo` 0.40's `Gpu::used_memory()` /
   `Gpu::total_memory()` return **bytes**: the crate's own `simple.rs` example
   prints `used / 1_000` as KB (verified on docs.rs, per AGENTS.md's
   docs-first rule). `src/sysstats.rs` divided the raw value by 1024 once, as
   if it were KiB, so `used_mib` / `total_mib` carried a 1024× factor into the
   card figure, the card sub-line and the status-bar `vram u/t MiB` readout.
   True values behind the screenshot: ≈235 MiB used of ≈11.8 GiB total. The
   sampler now converts bytes → MiB (`/ 1024 / 1024`).
2. **Chart scale.** `sparkline` normalised its y-axis to the observed maximum
   of the series. A model-resident VRAM footprint is near-constant, so the
   whole curve sat at 100% of the chart and the column-based area fill became
   an opaque slab — the "broken graph" look. `DashCard` gained a
   `scale: Option<f32>` field: the memory cards (VRAM, System RAM) pass the
   device's total capacity, so fill height = the true fraction of memory in
   use (VRAM ≈2% here), and samples above capacity (shared-memory spill) are
   clamped to the chart top. Activity cards (Speed, GPU %, CPU %) keep the
   observed-maximum scaling the user confirmed correct on 0.5.4.

Version 0.5.4 → 0.5.5; `CHANGELOG.md` entry added. Verification here is static
review only (no builds in this workspace, per AGENTS.md); awaiting the user's
build.

## 0.5.0 — raw serve metrics removed (2026-12-24)

User request: drop the Dashboard's "serve /metrics (raw)" and "serve
/v1/vram (raw)" panels. The panels were fed by a 1 Hz poll of the engine's
HTTP endpoints, so the whole chain was removed to keep the build
warning-free and the app quiet:

- `src/app.rs`: dashboard panel block; `metrics_rx` / `serve_metrics` /
  `serve_vram` / `metrics_due` fields; the `poll()` fetch thread +
  `try_recv` merge; the `metrics_due` seed on start and the resets on exit.
- `src/telemetry.rs`: `fetch_serve_metrics` (the serve HTTP section) and the
  module doc's polling clause.
- `src/cli_spec.rs`: `serve_addr` (only the poll read the listen address).
- `Cargo.toml`: `ureq` dependency dropped (last use). Note: `AGENTS.md`'s
  stack line still lists `ureq 3` and the project context still mentions the
  `/metrics` + `/v1/vram` endpoints — stale since this pass; update on
  request.

The Dashboard keeps the engine-reported hint line (VRAM free / RAM reserved /
tok/s scraped from the engine's own logs) and the raw Terminal log.

## 0.4.1 — top-bar pulse artifact (2026-12-24)

User screenshot: a stray accent caret floating in the top bar at a quarter of
its width (the area they boxed). Root cause: `paint_pulse` anchored the brand
ECG beat to `ui.cursor().min` — the content baseline — instead of the bar's
bottom hairline, the deferred "pulse placement" polish from the 0.2.0 open
list. The bar already ends in the panel separator hairline, so the decorative
pulse was **removed** rather than left mis-anchored; `color::ACCENT_EDGE`
stays in `theme.rs` as a reserved token for a future, correctly anchored
pulse. Version 0.4.0 → 0.4.1; awaiting the user's build.

## 0.4.0 — serve-only command (2026-12-24)

User request (with a screenshot of the top-bar selector): remove the `serve`
and `chat` options/command from the selector and make `serve` the default
command. The selector only ever offered those two subcommands, so the whole
dropdown is gone and `serve` is fixed at compile time.

### What changed

- `src/app.rs`:
  - New `const COMMAND: &str = "serve"` — the only subcommand the GUI drives.
  - Removed the top-bar `ComboBox::from_label("command")` selector and the
    `App::command` / `App::stdin_text` fields; every `self.command` use now
    references `COMMAND` (argv build, preset save/load, serve `/metrics` +
    `/v1/vram` polling, dashboard card sub-line, command preview).
  - Removed the interactive `chat` stdin box from the Terminal tab.
  - The dashboard's raw serve-metrics panel is now unconditional (the command
    is always `serve`).
- `src/cli_spec.rs`: dropped `COMMANDS`; the module doc now says the GUI
  drives `serve` only. `specs_for` / `build_argv` keep their signatures (the
  `chat` fallback arm stays as CLI documentation).
- `src/settings.rs`: dropped `last_command` (never read or written again;
  older files with it — and a stale `chat` values map — load fine, serde
  skips unknown fields).
- `src/runner.rs`: dropped the dead stdin machinery the chat UI fed
  (`EngineRun::stdin`, `write_stdin`); the child is spawned with
  `Stdio::null()` so the build stays warning-free (the first 0.4.0 build
  reported exactly these two `dead_code` warnings).
- `Cargo.toml`: version 0.3.0 → 0.4.0; `CHANGELOG.md` entry added.

### Build confirmation

2026-12-24: the first 0.4.0 build in the user's sandbox reported exactly the
two expected `dead_code` warnings (the runner's stdin machinery), removed in
`d21160c`; the rebuild is **clean — 0 errors, 0 warnings** (user-confirmed).
The user approved the tag and `v0.4.0` was cut 2026-12-24.

## 0.3.0 settings persistence (2026-12-22)

User request: remember the last-used window/interface size and all
arguments/options (model, mmproj, …) across restarts. Storage stays at
`%APPDATA%\ruststrata-ui\settings.json` — the user's "settings.json next to
the exe" idea was withdrawn once the existing location was pointed out.

### What changed

- `src/settings.rs`: new `window_size: Option<[f32; 2]>` field (`#[serde(default)]`
  — 0.2.x files without it still load), in **egui points**.
- `src/main.rs`: loads `Settings` once before `run_native` — the window opens
  at the saved size (sanity-filtered, else 1280×860) and the same struct is
  moved into `App::new(settings)` (`AppCreator` is `FnOnce` — verified);
  `NativeOptions::persist_window = false`.
- `src/app.rs`:
  - **Bug fix:** `App::values` (the clone the UI edits) is now synced into
    `settings.values` by every save (`App::persist_settings`). Before, every
    `settings.save()` wrote the stale load-time copy — argument values were
    never actually persisted.
  - `capture_window_size` (called from `logic`) tracks
    `frame.winit_window().inner_size()` ÷ `pixels_per_point`, skipping
    maximized / fullscreen / (0×0) minimized frames — the same rule and unit
    math as egui-winit's own `WindowSettings` / `WindowGeometry` (verified
    against the 0.38.1 source: `initialize_viewport_builder` feeds points to
    `with_inner_size`, so the save/restore round-trip is unit-consistent and
    DPI-stable).
  - Debounced writes: edits mark dirty; `logic` flushes ~0.5 s after the last
    change (`SETTINGS_SAVE_DELAY`), with a repaint request so an idle window
    still gets the write frame. Engine start/stop, command switch, preset load
    and `App::on_exit` write immediately. Save failures now log to the
    terminal instead of being silently ignored.
  - Settings tab gained a one-line hint that size + arguments are saved.
- APIs verified against egui/eframe 0.38.1 (no-build rule):
  `eframe::Frame::winit_window` (no feature gate), `InputState::pixels_per_point`
  (public), `AppCreator = FnOnce`, `App::on_exit` (no-`glow` signature —
  `glow` is *not* a default eframe feature; the default renderer is `wgpu`),
  winit `Window::{inner_size, is_maximized, fullscreen}` (the same calls
  egui-winit 0.38.1 itself makes in `window_settings.rs`).

## 0.2.1 UI pass (2026-12-22)

Three user-reported issues, all fixed in `src/app.rs` + `src/theme.rs`. Each
root cause was verified against the **egui 0.38.1** source fetched from GitHub
for the check (the scratch copy was deleted afterwards), not guessed.

### 1. Scrollbar parked mid-panel (Run tab)

`ScrollArea::new` defaults to `auto_shrink: Vec2b::TRUE` (`[true, true]`). In
`ScrollArea::end`, for the **disabled x-axis** with `auto_shrink[0] == true`,
`inner_size.x = content_size.x` — so a *vertical* scroll area **shrinks to its
content width**. The Run tab's content is a narrow argument grid, so the area
(and its scrollbar) collapsed to that width and floated beside the options
instead of at the window's right edge.

**Fix:** `.auto_shrink([false, false])` on all four tab scroll areas (Run,
Terminal, Dashboard, Settings). `[bool; 2]` converts into `Vec2b`.

### 2. Dashboard cards collapsed to one character per line

The old dashboard was `egui::Grid::new("stats").num_columns(3)` of
`stat_card()` = `Frame::show(...)`, which **shrink-wraps** (`Frame`'s prepared
outer rect is `content_ui.min_rect() + margins`). `Grid`'s first-pass cell
width is `min_cell_size.x` (`interact_size.x`), and `Grid::advance()` records
the *wrapped* `widget_rect.width()` back into `col_width` — a feedback loop
that squeezed each column until text wrapped one glyph per line
("DE/CO/DE", "1/9/7/9…").

**Fix:** the dashboard no longer uses `Grid` + `Frame` for cards. Cards are
placed at **explicit rects** (`Ui::allocate_exact_size` per row, cards at
computed x offsets) and painted with `Painter::rect` + a child `Ui` bounded by
`UiBuilder::new().max_rect(inner)`. Two subtleties handled:

- `Ui::new_child` **inherits the parent's layout** — the parent here is a
  horizontal grid row, so the child is given an explicit
  `Layout::top_down(Align::LEFT)`.
- `Ui::new_child` also inherits the parent's **clip rect**, not `max_rect`, so
  the child calls `shrink_clip_rect(card_rect)` to keep content inside the
  hairline border.

Card metrics: `CARD_MIN_W = 280`, `CARD_H = 168`, `CARD_GAP = 10`, 1–4 columns
from `available_width()`. Six cards: **Model** (file basename heading,
`chat · engine <ver> · up m:ss` sub-line, context / decode-avg / prefill-avg
rows), **Speed**, **GPU**, **VRAM**, **CPU**, **System RAM** — the last five
each a mono figure + unit, a muted sub-line and a bottom sparkline.

### 3. Checkbox style

egui 0.38 moved widget styling behind a **feature-gated** (`experimental`)
`widget_style` module (`CheckboxStyle`, `ui.widget_style`) — unusable without
enabling an egui feature. So the checkbox is **custom-drawn**
(`theme_checkbox`): a 16px zero-radius square, `Painter::rect_filled` with
`color::ACCENT` + a black 2px check mark when on, empty (hairline
`STROKE_2`, `HOVER` wash + `STROKE_3` on hover) when off. The optional label is
a clickable `egui::Label`, so the whole row toggles. Both `ui.checkbox` call
sites (Run flag rows, Terminal autoscroll) now use it.

### Supporting changes

- `App::sys_history: VecDeque<SysSample>` (cap `HISTORY_LEN = 240`) fed in
  `App::poll` from the 1 Hz sampler, so CPU / RAM / VRAM / GPU-load cards can
  chart their own series (previously only decode speed had a sparkline).
- `theme::CHART_AREA` token (15% accent tint) for sparkline area fills.
- New helpers in `src/app.rs`: `DashCard`, `dash_card`, `sparkline`, `mean`,
  `min_max`, `tok_s1`, `tok_s0`, `theme_checkbox`. `stat_card` removed.
- APIs were reviewed against the egui 0.38.1 source (no-build rule):
  `Ui::new_child` / `UiBuilder::max_rect` / `Ui::cursor` /
  `Ui::allocate_exact_size`, `Painter::rect{,_filled,_stroke}` / `line` /
  `hline` / `circle_filled` / `text`, `Label::new().truncate().sense()`,
  `Layout::top_down`, `Align::LEFT`, `egui::StrokeKind`, `ScrollArea::auto_shrink`.

### Build finding — 0.2.1 (1 error, fixed)

The user's first 0.2.1 build produced **exactly one** error (vs. 38 for the
0.2.0 restyle — the source review held up):

| # | Error | Where | Cause | Fix |
|---|---|---|---|---|
| 1 | `E0382: borrow of moved value: pts` | `src/app.rs` `sparkline` | `Painter::line(points: Vec<Pos2>, …)` takes the points **by value**, so `painter.line(pts, …)` moves `pts`; the following `pts.last()` borrowed it after the move | Read the point first — `let last = pts.last().copied();` (`Pos2` is `Copy`) — then `painter.line(pts, …)`, then paint the dot. Keeps the draw order (line, then dot on top) with no clone |

**Lesson for future passes here:** when a `Painter` method takes a `Vec` /
`String` / other non-`Copy` argument **by value**, nothing may borrow it
afterwards. Grep for `painter.line(` / `painter.text(` / `.galley(` before
committing. Everything else in 0.2.1 compiled clean.

## Build findings — 0.2.0 restyle (38 compile errors)

The user built 0.2.0 in their sandbox and got **38 errors**. They are **not** an
egui problem — egui/eframe 0.38 is the intended stack. They are API mismatches
introduced by the restyle (code written against recalled APIs and never compiled
here, per the no-build rule). "Impulse" is the **design language** in
`UI_IMPULSE.md`, translated into egui code via `src/theme.rs`; it has no runtime
of its own. Five root causes, each verified against the 0.38.1 source / docs.rs:

| # | What's wrong | Where | Cause | Fix |
|---|---|---|---|---|
| 1 | Color tokens call a non-`const` fn in a `const` context | `src/theme.rs` color tokens, lines 34–79 (20 sites) | `Color32::from_rgba_unmultiplied` is `pub fn`, not `pub const fn`; the struct's fields are private, so literals won't work either | Use `Color32::from_rgba_unmultiplied_const(...)` — same semantics, `pub const fn` (verified on docs.rs) |
| 2 | `WidgetVisuals` not found at the `egui::` root (import fails; 5 literals cascade) | `src/theme.rs:16` import; literals at 374–413 | The type lives at `egui::style::WidgetVisuals`, not the egui root | Import from `egui::style` (e.g. `use egui::style::{Widgets, WidgetVisuals};`); the 6-field literals are otherwise correct |
| 3 | `Margin::same` called with `f32`, wants `i8` | `src/app.rs` 314/326/338/347/1038/1053/1077; `src/theme.rs` 417/418 (9 sites) | Signature is `Margin::same(margin: i8)` | Pass integer literals: `same(7)`, `same(0)`, `same(16)`, `same(10)`, `same(12)`, `same(8)` |
| 4 | `Align2::CENTER_LEFT` doesn't exist | `src/app.rs:470,477` | egui names `Align2` horizontal-then-vertical | Use `Align2::LEFT_CENTER` |
| 5 | `paint_pulse` passes a `Rect` where `Pos2` is expected; reads `.x`/`.y` off a `Rect` | `src/app.rs:1009–1029` | `Ui::cursor()` returns a `Rect` in 0.38; the code treats it as a `Pos2` | `let origin = ui.cursor().min;` (a `Pos2`); then `from_min_size(origin, …)` and `origin.x`/`origin.y` work unchanged |

**Status: all five fixes applied 2026-12-20** (`src/theme.rs` + `src/app.rs`):
20 const-token conversions, the `egui::style::WidgetVisuals` import, 9 integer
`Margin::same` args, 2× `Align2::LEFT_CENTER`, `ui.cursor().min` in
`paint_pulse`. Stragglers grepped clean. The user's first rebuild (on
`e2283f6`) **cleared all 38** and surfaced a **6th error** borrow-check could
not reach while name resolution failed: `prop` (`FontFamily`, not `Copy`)
moved at the `TextStyle::Body` insert (theme.rs:276), reused at
`TextStyle::Small` (theme.rs:285) → E0382. Fixed by `prop.clone()` at both
use sites (this commit). Awaiting the next rebuild.

**Verification method here:** static review + docs.rs / ecolor 0.38.1 source (no
builds, per AGENTS.md). After editing, grep `src/` for stragglers
(`from_rgba_unmultiplied(`, `Margin::same(`, `CENTER_LEFT`, `ui.cursor()`) —
rustc may have suppressed downstream errors behind the first ones.

## Runtime findings — first launch (2026-12-20)

The clean build launched and **panicked on the main thread** (debug build; the
release build would do the same, silently — no console subsystem):

    Failed to find Name("heading") in Style::text_styles. Available styles:
    [Small, Body, Monospace, Button, Heading]

That is egui 0.38.1 `style/text_style.rs:65` (`TextStyle::resolve`), and the
listed styles are the pristine egui defaults — `theme::apply`'s 15 named role
registrations were **not in the style being resolved against**, even though
`App::logic` (which installs the theme on the first frame) is documented to run
before every `App::ui`, and `ctx.all_styles_mut` is egui's documented API for
exactly this (the `Style` docs show `style.text_styles = …` via
`all_styles_mut`; verified on docs.rs). The only consistent explanation is a
**timing race**: the style egui resolves against in the first pass was settled
before `logic()`'s first-frame apply landed.

**Fix:** install the theme in the **app creator** — `theme::apply(&cc.egui_ctx)`
in `main.rs` — the eframe-documented place to customize egui (`CreationContext`
hands you the context), guaranteed before the first pass. The first-frame apply
in `App::logic` stays as a safety net. **If a future launch still panics here:**
run with `RUST_BACKTRACE=1` (the panic message says so) — the stack will show
exactly who resolves the role style and when.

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
| UI restyle decisions | **Confirmed by user 2026-12-20:** (1) layout = **sidebar + top bar + bottom status strip** (direction A); (2) accent = **lime `#c6ff3d`**; (3) **bundle OFL Chakra Petch + JetBrains Mono** (done — `assets/fonts/`, a subset of the gitignored `fonts/` downloads). Implementation landed as **0.2.0** (untagged) 2026-12-20; its 38 build errors (see **Build findings**) have the five verified fixes **applied** 2026-12-20 — awaiting the user's rebuild, then runtime verification. |
| Reference project | `ref/impulse/` is gitignored (`/ref/`): kept on disk for research, never committed (GPL-3.0) |
| Settings persistence (0.3.0) | Keep the existing `%APPDATA%\ruststrata-ui\settings.json` (the user's "next to the exe" idea withdrawn once the existing location was pointed out). Window size stored in egui points with egui-winit's `WindowGeometry` math; only the normal (non-maximized/fullscreen/minimized) size is captured. Debounced writes (~0.5 s idle) + immediate writes on lifecycle events and `on_exit`. `NativeOptions::persist_window = false` keeps eframe's feature-gated window storage from competing with the file. |

## What exists

- `Cargo.toml` — eframe/egui 0.38, rfd 0.18, sysinfo 0.40, serde,
  anyhow, crossbeam-channel, regex, dirs, tray-icon 0.29, png 0.18,
  winit 0.30.
  Rust 1.95+ / edition 2024.
- `src/cli_spec.rs` — declarative spec of ~70 options for chat/serve
  (transcribed from `rust.exe serve --help` of 1.9.1), argv builder (including
  repeatable and two-token options), preset read/write in the engine's
  `name = value` format.
- `src/runner.rs` — spawn with piped stdio, line-reader threads, chat stdin
  pipe, `taskkill /T /F` tree-kill on Windows.
- `src/telemetry.rs` — ANSI stripper, speed-log regex parsers, serve HTTP
  polling (`/metrics`, `/v1/vram`, raw bodies).
- `src/sysstats.rs` — 1 Hz sampler: CPU %, RAM, GPU VRAM via sysinfo `Gpus`.
- `src/app.rs` — Impulse shell (top bar / sidebar nav / status strip) + the four
  restyled tabs (Run / Terminal / Dashboard / Settings); the 0.2.1 dashboard
  card grid (`DashCard` / `dash_card` / `sparkline`) over a rolling
  `sys_history`; custom `theme_checkbox`; command preview; engine-version
  display. Engine / telemetry logic unchanged from 0.1.0.
- `src/fonts.rs` — bundled OFL font registration (Chakra Petch + JetBrains
  Mono; weight-specific named families).
- `src/theme.rs` — Impulse "hud" theme: §1.1 color tokens (incl. `CHART_AREA`,
  the sparkline area tint), §1.2 text-role scale, `apply()` (fonts + text
  styles + surfaces / hairlines / zero radius + 4px-grid spacing).
- `assets/fonts/` — bundled OFL font subset + licenses + provenance README.
- `src/settings.rs` — `%APPDATA%\ruststrata-ui\settings.json` persistence:
  engine path, per-command argument values, **last window size and position**
  (0.3.0 size, 0.7.0 `window_position` + scale factor) and **close-to-tray
  toggle** (`close_to_tray`, 0.6.0; all `#[serde(default)]`, so older files
  load).
- `src/window.rs` — (0.7.0) multi-monitor position restore: restores the saved
  outer position if it is still on a connected monitor, otherwise clamps it
  onto the best-overlap/primary monitor before the window is first shown.
- `src/tray.rs` — system tray icon + Show/Quit menu (0.6.0); decodes
  `assets/rust.png` (committed, 32×32 RGBA) and routes tray/menu events to
  `App` through a channel + `Context::request_repaint`.
- `UI_RESEARCH.md` — earlier UI design research (superseded by `UI_IMPULSE.md`).
- `UI_IMPULSE.md` — **the restyle brief** (now implemented in 0.2.0): Impulse
  token system, component recipes, egui 0.38 mechanisms (verified against
  source), phased plan.
- `ref/impulse/` — reference project on disk, gitignored, research-only.
- `AGENTS.md` — workspace rules (commit + HANDOFF discipline, no-build rule).
- `CHANGELOG.md`, `README.md` — docs.

## Known risks / unverified

1. **0.2.0 runs, but only at smoke-test depth.** The user confirmed the build
   (0 errors / 0 warnings) and that the app works normally — the Impulse shell
   renders. Not yet verified: behavior against a real engine (log formats,
   chat stdin, serve startup, `/metrics` + `/v1/vram` schemas) and a visual
   pass (fonts/glyphs, hairlines, hover wash, layout at min / default sizes).
2. **Log regexes** target formats verified in 1.8.5; unverified against a
   live run (no GGUF model available here). Dashboard warns when tok/s lines
   don't parse — that warning is the signal to re-verify formats for newer
   engine releases (GUI itself is version-agnostic now).
3. **`/metrics` and `/v1/vram` schemas unknown** — shown raw until confirmed
   against a live `serve` instance.
4. `--mtp` bare flag (no value) not expressible yet; number or empty only.
5. `--pretty` needs a real TTY — GUI runs default timestamped-log mode.
6. **Restyle verified only at smoke-test depth.** The user confirmed the app
   builds (0/0) and runs correctly — the shell renders. Phases 1–7 were
   compile-checked by inspection only (no builds here), which **missed the 38
   API errors** in **Build findings**; the bundled fonts, `theme::apply` and
   the new shell/tabs have now had one successful run but no dedicated visual
   pass. Watch for in a deeper pass: missing-glyph fallbacks
   (geometric shapes ■ ▶ ▸ may fall back to a built-in font), `WidgetVisuals`
   state coverage, and whether the accent-filled Start button shows a hover wash
   (an explicit `.fill()` may override the hovered visual — needs `Frame::begin`
   if so).
7. **Restyle polish deferred** (acceptable for 0.2.0): the brand pulse is
   painted at the top bar's content baseline (a few px above the true bottom
   hairline); sidebar nav labels are bold but untracked (painter text can't bake
   letter-spacing); log lines are not row-striped. Revisit if the look needs
   tightening after a real run.
8. **0.2.1 builds clean and is user-confirmed, but only at smoke-test depth.**
   The user's first build reported exactly one error (the `E0382` in
   `sparkline`, see **Build finding — 0.2.1**); after that fix it builds with
   no errors and the user confirms all three changes are applied. Still not
   verified: behaviour against a real engine and a dedicated visual pass at the
   940×620 min / 1280×860 default sizes (card content vs. the 168px height at
   narrow widths).
9. **Sparkline area fill is column-based** (2px `rect_filled` strips), not a
   tessellated polygon — cheap and good enough at card scale, but it will show
   slight stairstepping on steep curves. Swap for `Shape::triangle` strips or a
   `tessellation` if it ever looks wrong.
10. **0.3.0 persistence is unverified at runtime** (no-build rule). Watch for:
    a restored window size larger than the current monitor (the size is not
    clamped to monitors at restore — delete `settings.json` to reset);
    maximized/fullscreen *state* itself is not persisted, only the last normal
    size; an edit closed within the ~0.5 s debounce is covered by the
    `on_exit` flush (the no-`glow` signature — if eframe's features ever change
    so `glow` is on, the trait method takes a glow-context argument and
    `App::on_exit` must follow or it stops compiling).
11. **0.6.0 close-to-tray is unverified at runtime** (no-build rule). It adds
    `tray-icon` 0.29 + `png` 0.18 (and their transitive crates) and relies on
    the tray handlers waking a hidden window's logic-only pass. Watch for:
    the tray icon not appearing on Windows (the Log tab records
    `tray icon unavailable: …` and closing still exits), left-click /
    double-click not restoring the window, the hidden window not processing
    tray events, or Quit from the tray menu not exiting. Also remember the
    first build with these new crates may report API mismatches that this
    static pass could not compile-check.
12. **0.7.0 window-position restore is unverified at runtime** (no-build rule;
    adds a direct `winit` 0.30 dependency). Watch for: a compile mismatch in
    `window.rs` (winit API naming), the window appearing at the saved spot on
    secondary/left/upper monitors (negative coordinates), mixed-DPI monitors
    restoring at the right size/position, moving the display away then
    relaunching landing on a visible monitor (clamped), and position updates
    persisting after a drag + close (debounce + `on_exit`). If a stale
    off-screen position ever survives, delete `window_position` (or the whole
    `settings.json`) to reset. `ViewportBuilder::with_position` was avoided on
    purpose because of winit's creation-monitor scale conversion.
13. **0.8.0 CLI-spec sync is unverified by a build** (no-build rule). Low risk
    (spec constructors + a match guard in `render_arg`), but if the build
    complains, check the new `ArgSpec.arity` field initializers and the
    `Kind::Text | Kind::Number` hint match in `src/app.rs`. The new 1.9.1
    flags were not exercised against the engine here; if `--kv` typing or the
    `FIRST LAST` pair is wrong, the engine's own CLI error appears in the Log
    tab.
14. **0.8.1 grid spacing is visually unverified** (no-build rule). Watch for
    the field column becoming too narrow at the 940×620 minimum window size
    after the extra 8 points of horizontal spacing; the values live in
    `render_run_tab`'s `.spacing([20.0, 12.0])`.

## Next steps (in order)

1. ~~Apply the five Build-findings fixes~~ — **done** (`e2283f6`, `844b383`).
   ~~Fix the first-launch panic~~ — **done** (`1130552`). Do **not** tag yet.
2. ~~User rebuilds and runs; confirm the Impulse shell renders~~ —
   **done, user-confirmed 2026-12-20**: builds clean (0 errors / 0 warnings)
   and works normally.
3. ~~Tag `v0.2.0`~~ — **done, tagged 2026-12-20** (user-approved after the
   successful build + run).
4. ~~User rebuilds 0.2.1 and checks the three fixes~~ — **done,
   user-confirmed 2026-12-22**: builds with no errors and all three changes
   (scrollbar at the panel's right edge, dashboard card + sparkline grid,
   Impulse checkboxes) are applied.
5. ~~Decide on tagging `v0.2.1`~~ — **done, tagged 2026-12-22** (user-approved
   after the clean build + confirmation).
6. **Runtime-verify the restyle** against a real GGUF (optional now):
   fonts/glyphs render, theme surfaces + hairlines look right, top bar /
   sidebar / status strip lay out at the 940×620 min and 1280×860 default,
   Start/Stop + command selector work, the four tabs render. Fix anything
   that looks off (hover wash, pulse placement, nav tracking) in 0.2.2.
7. Verify live engine behavior: log formats, chat stdin, serve startup,
   `/metrics` + `/v1/vram` schemas → then upgrade dashboard from raw JSON to
   parsed fields.
8. **User rebuilds 0.3.0 and verifies the persistence round-trip**: resize the
   window, set a model/mmproj + a couple of options, restart — the window opens
   at the same size with the same values. Then approve a `v0.3.0` tag.
9. Extend spec to `generate` / `bench` if wanted.
10. **User rebuilds 0.6.0 and verifies close-to-tray**: enable Settings →
    System tray, confirm the tray icon appears from `assets/rust.png`; click
    the window X (app hides, engine keeps running); left-click the tray icon
    and use the right-click Show / Quit menu; confirm Quit exits for real and
    turning the toggle off removes the icon and restores normal close. Report
    any compile errors (new `tray-icon`/`png` deps) or runtime issues before
    tagging `v0.6.0` (and `v0.5.8`, still untagged).
11. **User rebuilds 0.7.0 and verifies window position persistence**: move
    the window to a different spot on the primary monitor, and if available to
    a secondary monitor (including one left of / above the primary with
    negative coordinates), close and relaunch — it should reopen at the same
    spot and size. Disconnect a secondary monitor used for the saved position
    and relaunch — it should clamp onto a remaining visible monitor instead of
    opening off-screen. Check mixed-DPI monitors if available. Report compile
    errors (direct `winit` dependency / `window.rs`) before tagging `v0.7.0`
    (also `v0.6.0`/`v0.5.8` untagged).
12. **User rebuilds 0.8.1 and checks the updated Run tab**: confirm the new
    Control vectors section and 1.9.1 options render, the two-token
    `--control-vector-layer-range` preview shows `FIRST LAST` as separate
    tokens, the `--kv` / `--reasoning-effort` text fields and `q5` cache
    dropdown options work, and the argument grid now has comfortable space
    between labels, fields and rows. Report compile errors before tagging
    `v0.8.1` (also `v0.8.0`/`v0.7.0`/`v0.6.0`/`v0.5.8` untagged).

## How to resume

Read `AGENTS.md` (rules), this file (state), then `src/` as needed. Start
every session by checking `git log --oneline -5` and `git status`.
