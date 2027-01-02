# Changelog

All notable changes to this project are documented here.
Format follows [Keep a Changelog](https://keepachangelog.com/); versioning follows SemVer.

## [0.15.0] - 2027-01-02

### Added
- **Single-instance guard.** Launching RuststrataUI while an instance is
  already running no longer opens a second window. The first process holds a
  Windows named mutex (`Local\RuststrataUI.SingleInstance`) for its lifetime;
  a second launch exits immediately before loading settings or starting the
  GUI, and makes a best effort to restore, show and focus the existing window
  (including a window hidden to the system tray). If the existing window cannot
  be found, a small "already running" message box is shown. The OS releases
  the mutex when the process exits, so crashes leave no stale lock.

## [0.14.0] - 2027-01-02

### Changed
- **CLI argument surface updated to rustingstrata 1.9.8.** `src/cli_spec.rs`
  re-synced against `rust.exe serve --help` of the root engine binary
  (rustingstrata 1.9.8; previous sync targeted 1.9.3).

### Added
- New `serve` option in the Run tab (Serving section):
  - `--kv-codec <FILE>` - experimental Qwen4 shared KV cache codec (`.kvb`);
    CUDA or Vulkan, including local layer splits; one slot, text only. Requires
    `--model` and cannot be combined with `--router`.

### Changed
- `--arena` tooltip refreshed for the 1.9.8 help text (expert placement notes
  for discrete Vulkan, NemoChonk and HIP).

## [0.13.0] - 2026-12-31

### Changed
- **CLI argument surface updated to rustingstrata 1.9.3.** `src/cli_spec.rs`
  re-synced against `rust.exe serve --help` of the root engine binary
  (rustingstrata 1.9.3; previous sync targeted 1.9.1).

### Added
- New `serve` options in the Run tab:
  - **Hardware** — `--watchdog` (RAM watchdog / working-set governor, opt-in
    SSD-wear protection), `--resident-layers <N>` (dense layer streaming:
    first N layers stay in VRAM, the rest stream from host RAM) and
    `--weight-stream <sync|async>` (streaming mode, used with
    `--resident-layers`).
  - **Context & cache** — `--kv-stream` (page/stream the KV cache between
    host RAM and VRAM for contexts larger than VRAM), `--kv-resident-mib` and
    `--kv-resident-mib-decode` (paged-pool resident VRAM budgets, prefill /
    decode), `--kv-stream-mtp` (page the MTP draft head's KV too),
    `--ctx-checkpoints <N>` (context checkpoints per slot for
    recurrent-layer models, default 8) and `--checkpoint-min-step <N>`
    (minimum checkpoint spacing in tokens, default 4096).

### Changed
- `--backend` dropdown gained **metal** (default is now described as Metal on
  macOS, otherwise CUDA then Vulkan).
- `--k` / `--v` dropdowns gained **f32** (CPU cache type); the `--kv` hint
  now mentions f32 as the CPU default alongside f16 for GPU.
- All option tooltips refreshed from the 1.9.3 help text.

## [0.12.0] - 2026-12-30

### Added
- **Reset button in the status bar.** A small outlined `RESET` button now sits
  in the bottom status bar, to the left of the `ruststrataui vX.Y.Z` branding.
  Clicking it resets **all command arguments to the engine defaults** — every
  Run-tab field goes back to "no flag passed" (clean slate) — and the reset is
  written to `settings.json` immediately, so it survives a restart. The
  action is reported in the status line and the Log tab ("arguments reset to
  defaults"). Window size/position, accent, tray toggle and section collapse
  state are untouched. Hovering the button shows a tooltip.

### Changed
- **RESET button restyled: borderless, accent on hover.** The outlined
  `Button` was replaced with allocated text (same pattern as the sidebar
  `nav_row`): no border/fill, plain `RESET` label in the status bar that
  turns the accent color while hovered. A `Button` widget's text color is
  fixed at creation, so hover-reactive coloring requires painting the label
  directly. Tooltip and click behavior unchanged.

### Fixed
- Build error `E0382` in `render_status_bar`: egui 0.38.1's
  `Response::on_hover_text` consumes the response by value, so the hover text
  call is now chained onto `ui.add(...)` before the click check instead of
  mutating a borrowed `resp`.

## [0.11.1] - 2026-12-29

### Changed
- **Run-tab section headings are now click targets.** Clicking the section
  title text (e.g. MODEL, HARDWARE) expands/collapses the section, same as
  the arrow; the arrow keeps working. The cursor shows a pointing hand over
  the heading. Implemented by adding `Sense::click` to the heading label's
  response in `render_run_tab` and calling `HeaderResponse::toggle` on click,
  so the egui-memory + `settings.json` persistence from 0.11.0 is untouched.

## [0.11.0] - 2026-12-29

### Added
- **Run-tab section collapse state persists across restarts.** The open/closed
  state of the Model, Control vectors, Hardware, Context & cache, Sampling,
  Speculative, Thinking and Serving sections is now saved to `settings.json`
  (`run_sections_open`) and restored on the next launch. First launch keeps the
  previous defaults (Model and Hardware open, the rest closed). Older settings
  files without the new field still load (serde default).

### Fixed
- Build error `E0277` in `render_run_tab`: `BTreeMap<String, bool>::get` was
  passed `&&str`; it now dereferences the section to `&str` (`get(*section)`).

## [0.10.0] - 2026-12-28

### Added
- README **Credits** section attributing the engine to the original
  Rusting Strata project (https://github.com/RustingStudio/RustingStrata).
- **Smooth dashboard graph updates.** Every dashboard sparkline (Speed, GPU,
  VRAM, CPU, System RAM) now eases from its previous curve to the newly
  sampled curve over ~400 ms (ease-out cubic) instead of snapping to the new
  shape on each 1 Hz update. The transition works on normalised heights across
  the chart width, so a growing or sliding history morphs smoothly and scale
  changes (e.g. a new observed maximum) glide too. The ease is driven by an
  immediate repaint request while it runs, so animations are fluid.
- **Smooth graph curves.** The sparkline stroke and translucent area fill are
  drawn with a monotone cubic Hermite spline (Fritsch–Carlson) instead of
  straight line segments, without overshoot around peaks or flat shelves.

### Changed
- README feature list renamed the **Terminal tab** to the **Log tab** and
  removed the stale stdin-box note (the tab has an autoscroll toggle, line
  count and Clear button).

## [0.9.1] - 2026-12-28

### Added
- **Engine auto-discovery fallback.** With an empty Settings engine path, the
  GUI now looks for `rust.exe` next to the GUI executable first and, if that
  is absent, falls back to the released engine filename
  `rustingstrata-windows-x86_64.exe` — so a freshly downloaded engine works
  without renaming it to `rust.exe`. An explicit Settings path still wins.

### Changed
- Settings → Engine path hint updated to mention the released-name fallback.
- README **Building** section: the rename to `rust.exe` is now described as
  optional.

## [0.9.0] - 2026-12-28

### Added
- **Selectable accent color (Settings → Color / Accent).** New framed section
  with the hint "Highlights selections and active controls" and a row of six
  circular swatches — Violet `#8A7BFF`, Cyan `#3DD6FF`, Orange `#FF9A3D`,
  Green `#3DFF8A`, Pink `#FF5CA5`, Lime `#C6FF3D` (default) — a ring around
  the selected hue and a name tooltip on hover. The accent now drives the
  brand dot, the START button, the selected-row marker in the sidebar, the
  RUNNING status dot, checkbox fills and check marks, sparkline curves / dots
  / area fills, and egui's link color. The choice is saved as `accent` in
  `settings.json`; a missing or unknown name falls back to lime.

### Changed
- The accent is now a runtime palette (`theme::Accent`) derived from the
  chosen hue instead of fixed `ACCENT_*` constants: hover lightens 15% toward
  white, and the soft / edge / chart-area washes are alpha tints of the base
  using the same alphas as the old lime tokens. Foreground on accent fills
  stays black — every offered hue keeps at least ≈6:1 contrast against black
  (the darkest, violet, included). The old `color::ACCENT*` / `CHART_AREA`
  constants were replaced by `DEFAULT_BASE`, `ACCENT_OPTIONS` and the
  `resolve` / `from_base` / `set_accent` helpers.

## [0.8.1] - 2026-12-27

### Fixed
- **Run tab argument grid is less cramped.** Increased the two-column grid
  spacing from 12×8 to 20×12 points: option labels now have more breathing room
  before their input fields, and rows are a little taller with a clearer gap
  between successive options.

## [0.8.0] - 2026-12-27

### Added
- **CLI argument surface updated to rustingstrata 1.9.1.** `src/cli_spec.rs`
  re-transcribed from `rust.exe serve --help` (and cross-checked with
  `chat --help`), adding the new options to the Run tab:
  - Model: `--ple-rows` (`auto`, `ram`, `disk`).
  - New **Control vectors** section: `--control-vector` and
    `--control-vector-scaled` (repeatable with `;`),
    `--control-vector-layer-range` (entered as `FIRST LAST` and emitted as two
    separate argv tokens), `--cvec-mode` (`add`, `project`), `--cvec-dir`, and
    `--cvec-off`.
  - Hardware: `--llama-numerics`, `--verbose`, `--fixed-experts`, and
    `--tail-skip`.
  - Context & cache: `--kv-host` (`all` or a layer index).
- **Expanded value support for existing options:** `--k` / `--v` dropdowns now
  include `q5`; `--kv` is a free-text field so K-V pairs like `f16-q8` can be
  entered; `--reasoning-effort` is a free-text field so numeric efforts
  (`0`..`0.99` for Inkling 2) are accepted alongside the named levels.
- All option tooltips refreshed from the 1.9.1 help text (new defaults,
  examples and value descriptions).

### Changed
- `ArgSpec` carries an `arity` (1 except the two-token
  `--control-vector-layer-range`) and the argv builder splits such values on
  whitespace; preset load/save round-trips them unchanged.

## [0.7.0] - 2026-12-26

### Added
- **Window position is remembered across launches, including multi-monitor
  layouts.** `settings.json` now stores `window_position` (outer top-left in
  physical pixels plus the capture-time scale factor) alongside
  `window_size`. The position is captured only while the window is in its
  normal state (not maximized, fullscreen or minimized), with the same
  debounce/immediate-save path as the size. At startup it is validated against
  the monitors connected *now*: if the saved top-left is still on any
  connected monitor the exact position is restored — including negative
  virtual-desktop coordinates on monitors left of or above the primary — and
  mixed-DPI setups are handled by applying physical coordinates directly to
  the hidden winit window before its first frame. If the saved monitor was
  disconnected or the layout moved the spot off-screen, the window is clamped
  onto the monitor it overlaps most (or the primary monitor if it overlaps
  none), so it never opens stranded off-screen. Older settings files without
  `window_position` still load unchanged. Adds the direct `winit` 0.30
  dependency (already used transitively by eframe) for the window/monitor
  geometry APIs.

## [0.6.0] - 2026-12-26

### Added
- **Close to system tray.** New Settings → System tray toggle (`close_to_tray`
  in `settings.json`, off by default; older settings files load it as off).
  When enabled, the app shows a tray icon built from the bundled
  `assets/rust.png` (32×32 RGBA, decoded at runtime with `png` 0.18) via
  `tray-icon` 0.29. Closing the window now hides RuststrataUI to the tray
  instead of quitting, while a running engine keeps serving. Left-clicking
  (or double-clicking) the tray icon, or choosing "Show RuststrataUI" from
  its right-click menu, restores, unminimizes and focuses the window;
  "Quit" in the tray menu exits for real even with the toggle on. Turning the
  toggle off removes the tray icon and restores normal close-to-quit
  behavior. If the tray icon cannot be created, closing still exits normally
  (the window is never hidden without a way to restore it) and the error is
  logged to the Log tab.

## [0.5.8] - 2026-12-25

### Added
- **MIT license text at the repo root.** `Cargo.toml` has declared
  `license = "MIT"` since the initial scaffold, but the repository never
  carried the license file itself; the standard MIT text (Copyright (c) 2026
  akshayalix) is now in `LICENSE`, and the README gained a License section
  pointing at it. No code changes.

## [0.5.7] - 2026-12-25

### Fixed
- **The VRAM and GPU cards show the engine's real numbers.** The 0.5.6
  `nvidia-smi` sampler parsed `name,utilization.gpu,memory.used,memory.total`
  but wrote the columns into rotated struct slots: utilization went to
  `used_mib`, `memory.used` to `total_mib` and `memory.total` to `usage_pct`.
  On the user's RTX 3060 with the engine loaded that rendered as "GPU 12288 %"
  (the card's total MiB as a percent), "VRAM 0.0 / 11.2 GiB" with sub-line
  "9 / 11442 MiB" (utilization as used, the engine's live 11442 MiB allocation
  as total), a VRAM sparkline flat at zero and a GPU sparkline pinned at its
  top. The three slots now match the query order; the cards, sparklines,
  sub-line and status-bar readout consume `GpuSample` by name and follow
  automatically.

## [0.5.6] - 2026-12-24

### Fixed
- **The VRAM / GPU cards no longer freeze at their first sample on Windows.**
  The sysinfo-backed GPU read (`DXGI QueryVideoMemoryInfo` → `CurrentUsage`)
  stayed pinned at its startup value in the field — the card showed 0.2 GiB
  while idle, running and generating — even though Task Manager and nvidia-smi
  tracked the engine's real allocations. The sampler now prefers `nvidia-smi`
  (`name,utilization.gpu,memory.used,memory.total`, csv in MiB / percent,
  `CREATE_NO_WINDOW`, ~5 s cadence) whenever the tool is present and succeeds,
  and falls back to sysinfo `Gpus` otherwise (non-NVIDIA machines keep the
  0.5.5 path). The VRAM figure, its sub-line and sparkline, the GPU
  utilization card and the status-bar VRAM readout all consume the same
  `GpuSample`, so they go live together.

## [0.5.5] - 2026-12-24

### Fixed
- **VRAM readings are no longer inflated 1024×.** sysinfo 0.40 reports GPU
  memory in **bytes** (its own example prints `used / 1_000` as KB), but the
  sampler divided the raw value by 1024 once, as if it were KiB — the
  dashboard showed "235.6 / 12113.0 GiB" on a 12 GB RTX 3060 (true: ≈235 MiB
  of ≈11.8 GiB), and the card sub-line and status-bar VRAM readout inherited
  the same factor. `sysstats.rs` now converts bytes → MiB explicitly.
- **The VRAM sparkline no longer renders as a solid block pinned to the top.**
  The sparkline scaled its y-axis to the observed maximum, so a steady, low
  VRAM footprint (~2% of capacity) sat at 100% of the chart and the area fill
  became an opaque slab. `DashCard` gained a `scale` field: the memory cards
  (VRAM, System RAM) scale to the device's total capacity, so fill height
  equals the fraction of memory actually in use, and over-capacity samples
  clamp to the chart top. Activity cards (Speed, GPU, CPU) keep the
  observed-maximum scaling.

## [0.5.4] - 2026-12-24

### Changed
- **The status bar no longer runs flush to the window frame.** Its panel
  inner margin was `same(0)`, so the left status group (dot + IDLE) started at
  x=0 and the right `ruststrataui vX` readout ended at the last pixel (user
  screenshot). The bar now uses `Margin::symmetric(7, 0)` — the top bar's
  horizontal inset — so both bars share the same edge and the two groups keep
  a few pixels of breathing room from the frame.

## [0.5.3] - 2026-12-24

### Fixed
- **Log-tab toolbar: one centreline, wider gap before Clear.** 0.5.2's
  `ui.horizontal` top-aligns the allocated checkbox square and its label
  against the taller Clear button (~5px off in the user's screenshot); 0.5.1's
  `with_layout` over-expanded instead and starved the log frame. The row is
  now `allocate_ui_with_layout` at a fixed height with
  `Layout::left_to_right(Align::Center)`: every item centres inside the
  requested space while the parent reserves only the content height. An
  `add_space(8.0)` widens the autoscroll → Clear gap (user request).

## [0.5.2] - 2026-12-24

### Fixed
- **The Log tab's log area no longer collapses.** 0.5.1 wrapped the toolbar in
  `Ui::with_layout(Layout::left_to_right(Align::Center))`; unlike
  `Ui::horizontal`, that child ui expands to the full available height, so the
  row centred itself mid-panel and the recessed log frame below was left with
  zero space (user screenshot: toolbar floating in a black void). The row is
  back to a shrink-wrapped `ui.horizontal`; the centreline alignment from 0.5.1
  still holds because `theme_checkbox` adds its square and label directly to
  the row.

## [0.5.1] - 2026-12-24

### Fixed
- **The Log-tab toolbar controls share one vertical centreline.** The
  autoscroll checkbox block sat ~5px above the row centre while the Clear
  button and the line count were centred (user screenshot): `theme_checkbox`
  wrapped its square + label in a nested `ui.horizontal` child UI that did not
  follow the toolbar row's alignment. The checkbox now adds its square and
  label directly to the caller's ui, and the toolbar is an explicit
  `Layout::left_to_right(Align::Center)` row (the top-bar pattern), so all
  controls centre on the same line. The flag rows that reuse the checkbox in
  the Run/Settings argument lists get the same consistency.

### Changed
- **The "Terminal" section is now "Log"** (user request): the sidebar nav
  entry `02 TERMINAL` reads `02 LOG`, and the tab renderer is
  `render_log_tab`.

## [0.5.0] - 2026-12-24

### Removed
- **The raw `serve /metrics` and `serve /v1/vram` panels are gone from the
  Dashboard**, at the user's request — and with them the whole chain that fed
  them: the 1 Hz HTTP poll (`telemetry::fetch_serve_metrics`), the app's
  metrics fields, `cli_spec::serve_addr` and the `ureq` dependency. The
  engine-reported hint line (scraped from the engine's logs) and the raw
  Terminal log remain the telemetry surfaces.

## [0.4.1] - 2026-12-24

### Removed
- **The stray brand-pulse caret in the top bar is gone.** `paint_pulse`
  anchored the ECG beat to the bar's content cursor instead of its bottom
  hairline, painting it as a floating glyph at a quarter of the bar's width
  (user-reported artifact). The top bar already ends in the panel separator
  hairline, so the decorative pulse — deferred polish in the Impulse brief —
  was removed instead of left mis-anchored. `color::ACCENT_EDGE` stays in the
  palette for a future, correctly anchored pulse.

## [0.4.0] - 2026-12-24

### Removed
- **Command selector gone; `serve` is the only command.** The top-bar dropdown
  that switched between the engine's `chat` and `serve` subcommands was removed
  at the user's request, along with the interactive `chat` stdin box on the
  Terminal tab. The GUI now always drives `rust.exe serve` (compile-time
  constant `COMMAND` in `src/app.rs`).
- `settings.json` no longer stores `last_command`. Older settings files that
  still contain it (plus a stale `chat` values map) load unchanged — serde
  ignores unknown fields — it is simply never read or written again.
- The runner's now-dead stdin pipe went with it: `EngineRun::write_stdin` and
  the stored `ChildStdin` are removed and the child is spawned with a null
  stdin, so the build is warning-free again after the selector removal.

## [0.3.0] - 2026-12-22

### Added
- **Settings persistence — the app now remembers your last session.** The
  window reopens at the size you last left it at (its normal, non-maximized
  size), and every argument value — model, mmproj, context size, sampling
  options — plus the engine path and selected subcommand survive a restart.
  All of it lives in the existing `%APPDATA%\ruststrata-ui\settings.json`;
  the new `window_size` field is optional (`#[serde(default)]`), so 0.2.x
  settings files still load.
- Window size is stored in egui points and converted with the same math
  egui-winit's own window persistence uses (physical pixels ÷
  `pixels_per_point`), so it comes back correctly on differently scaled
  displays. Maximized / fullscreen / minimized frames are ignored — the last
  *normal* size is what gets remembered. `NativeOptions::persist_window` is
  turned off so eframe's (feature-gated) window storage can never fight the
  settings file over the size.
- Argument and engine-path edits are written with a short debounce (~0.5 s
  after the last change, so typing does not hit the disk on every keystroke);
  engine start/stop, command switch, preset load and app shutdown
  (`App::on_exit`) write immediately. Save failures are now logged to the
  in-app terminal instead of being silently ignored.

### Fixed
- **Argument values were never actually persisted.** `App` edits its own clone
  of `settings.values`, but every `settings.save()` wrote the stale, load-time
  copy — so the model / mmproj / option choices reset on every restart even
  though the settings file existed. Every save path now syncs the live values
  into the settings struct first (`App::persist_settings`).

## [0.2.1] - 2026-12-22

### Fixed
- **The scrollbar no longer floats in the middle of the panel.** `ScrollArea`
  defaults to `auto_shrink([true, true])`, so a vertical area shrank to its
  *content* width and parked its scrollbar right next to the argument grid
  instead of at the window's right edge. All four tab scroll areas (Run,
  Terminal, Dashboard, Settings) now pass `.auto_shrink([false, false])` and
  fill the panel.
- **Dashboard stat cards no longer collapse to one character per line.** The
  old 3-column `egui::Grid` of shrink-wrapping `Frame` cards fed back on
  itself: each `Frame` shrink-wrapped to the width the previous column had
  already consumed, so every figure rendered as a vertical stack of
  single characters. Cards are now placed at explicit rects.

### Changed
- **Dashboard rebuilt as an Impulse card grid** (`Model`, `Speed`, `GPU`,
  `VRAM`, `CPU`, `System RAM`): each card is a hairline panel with an eyebrow
  title, a mono figure + unit, a muted sub-line, optional key/value rows and a
  bottom sparkline — translucent accent area fill, 1.5px accent line, and a dot
  on the newest sample. The grid is responsive (1–4 columns from the available
  width, 280px minimum card width, 168px card height).
- Every metric card now charts its own series: `App` keeps a rolling 240-sample
  `sys_history` fed from the 1 Hz `sysinfo` sampler, so CPU / RAM / VRAM / GPU
  load all get sparklines (previously only decode speed had one).
- **Checkboxes restyled** (`theme_checkbox`): a 16px zero-radius hairline
  square — accent-filled with a black check mark when on, empty (with a hover
  wash) when off — replacing egui's default checkbox on the Run flag rows and
  the Terminal autoscroll toggle. The label is part of the hit area.

### Added
- `theme::CHART_AREA` color token (15% accent tint) for sparkline area fills.

## [0.2.0] - 2026-12-20

### Added
- **Impulse "hud" restyle** of the whole GUI (`UI_IMPULSE.md`): dark tactical
  HUD, one lime `#c6ff3d` accent, uppercase tracked Chakra Petch display type,
  JetBrains Mono values, hairline borders, zero corner radius, no glow/blur.
- New shell layout replacing the old tab bar — a 52px **top bar** (brand mark +
  wordmark, command selector, primary Start / outline Stop), a 220px **sidebar**
  of numbered nav rows (accent marker on the active row), and a 30px **bottom
  status strip** (state dot + word, pid / tok·s⁻¹ / VRAM / engine version, app
  version).
- Bundled the official OFL **Chakra Petch** + **JetBrains Mono** fonts
  (`assets/fonts/`, with licenses + a provenance README; the full upstream
  downloads stay in the gitignored `fonts/` folder) plus the Impulse theme
  layer: `src/fonts.rs` (family registration, weight-specific named families)
  and `src/theme.rs` (§1.1 color tokens, §1.2 text-role scale, `apply()` for
  surfaces / hairlines / zero radius / 4px-grid spacing), installed once on the
  first frame.
- Restyled tab bodies — **Run** (tracked group headers, mono flag labels,
  recessed command-preview frame), **Terminal** (recessed mono log frame,
  accent-tinted stream colors, `/`-prompt chat input), **Dashboard** (hairline
  stat cards, accent sparkline), **Settings** (framed Engine / Presets sections,
  outline buttons).
- `UI_IMPULSE.md`: design brief researched from the `ref/impulse/` reference
  project (GPL-3.0, GPUI-based) — token system, component recipes, egui 0.38
  mechanisms, phased plan.
- `ref/` added to `.gitignore`: the reference project stays on disk for research
  but is never committed (GPL-3.0 code must not enter this MIT repo).

### Changed
- Dashboard stat cards now sit in a responsive 3-column grid (was a single row
  that could overflow) and RAM / VRAM readings are unified to MiB.
- Tab navigation moved from the horizontal tab bar to the sidebar; tab state and
  all engine / telemetry logic are unchanged.

### Fixed
- Build fix for the restyle (38 compile errors in the user's sandbox build;
  egui/eframe 0.38 itself is fine). Five API mismatches, each verified against
  egui/ecolor 0.38.1:
  - const color tokens use `Color32::from_rgba_unmultiplied_const` — the
    non-const constructor cannot be used in `const` initializers (20 tokens).
  - `WidgetVisuals` is imported from `egui::style`; it is not re-exported at
    the `egui` root.
  - `Margin::same` takes an `i8`: all 9 call sites pass integer literals.
  - `Align2::CENTER_LEFT` → `Align2::LEFT_CENTER` (egui names it
    horizontal-then-vertical) — sidebar nav number/label anchors.
  - `paint_pulse` takes the top bar's content origin as `ui.cursor().min` (a
    `Pos2`) instead of treating the `Rect` returned by `ui.cursor()` as a
    position.
  - `FontFamily` is not `Copy`: `prop` is cloned at both text-style insert
    sites (E0382 — a borrow-check error the first rebuild could not reach
    while the name-resolution errors stood).
  - First launch panicked (`TextStyle::Name("heading")` not found): the Impulse
    theme is now installed in the app creator (`cc.egui_ctx`) before the first
    frame, instead of only on the first `App::logic` tick, so the named role
    styles exist before egui resolves them.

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
