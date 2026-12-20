# UI_RESEARCH.md — UI design research for the planned restyle

> Research notes gathered 2026-12-18 for a future visual overhaul of
> RuststrataUI. Nothing here is implemented yet — this is the brief to work
> from when we do the restyle (planned after `v0.1.0`, likely 0.2.x).
> Stack stays **egui/eframe 0.38** unless a decision says otherwise.

> **UPDATE 2026-12-20:** the user supplied a concrete reference design —
> `ref/impulse/` (GPL-3.0 GPUI app). Its design language, tokens and an
> egui-translation plan are now in **`UI_IMPULSE.md`**; work from that file.
> It resolves the open question below: Impulse's own structure is
> **sidebar + top bar + bottom status strip**, so direction **A** is the
> concrete recommendation (pending user confirmation). Sections 1-2 here
> (principles, egui capabilities) remain valid background.

## 1. Design principles worth applying

General principles that map directly onto egui apps
([visual hierarchy primer](https://visualhierarchy.co/ui-design-principles-and-guidelines),
[7 UI design principles](https://www.kaarwan.com/blog/ui-ux-design/ui-design-simplified-7-must-know-principles-stunning-interfaces?id=1021)):

1. **One primary action per view, visually dominant.** In this app the
   primary action is Start/Stop; everything else (command picker, form) is
   secondary. Today they share one undifferentiated top bar.
2. **Consistent spacing scale.** Pick an 8 pt grid (8/16/24) and stick to
   it. egui's defaults are a bit tight; raise `Style::spacing::item_spacing`
   and `window_margin` once, globally, instead of per-widget hacks.
3. **Restrained color: neutral base + one accent.** Dark neutral grays for
   chrome, one accent (e.g. a green/teal) for the primary action and
   "running" state, semantic red only for Stop/errors. Avoid rainbow
   stat cards; differentiate cards by label weight, not color.
4. **Typography hierarchy over decoration.** Size/weight do the work:
   section titles > card values > labels > hints. egui exposes this via
   `TextStyle` (Heading/Body/Small/Monospace) — use `ui.strong`,
   `.small()`, `.weak()` consistently (the app already does; keep it).
5. **Show state, don't narrate it.** Engine state (idle/running/stopping,
   pid, version, tok/s) belongs in a persistent status surface, not in
   transient log lines.

## 2. egui-specific capabilities to use (0.37–0.38)

- **Native colored emoji / any system glyph** since 0.37
  ([egui 0.37 changelog](https://github.com/emilk/egui/blob/master/CHANGELOG.md)):
  icons need **no extra crate** — `▶`, `⏹`, `📊`, `⚙️`, `🗂` render as proper
  glyphs. This replaces the current text-button labels (`▶ Start`) with
  icon+label buttons. For a consistent icon set, an icon font (Phosphor,
  Lucide) can be loaded via `FontDefinitions` + a dedicated `FontId`, but
  emoji is the zero-dependency path and looks good in dark themes.
- **Theme system**: built-in light/dark with an OS-preference switch
  (`egui::SystemTheme`, `global_theme_preference_buttons`); per-widget
  styling via `Style::visuals` (`WidgetStyle`s: buttons, checkboxes,
  selection, etc.). 0.35+ adds an experimental `StyleProvider`/theme-plugin
  API (`ctx.add_widget_theme::<ButtonStyle>(...)`) — evaluate when stable,
  not required for the restyle.
- **`egui_plot`** ([docs](https://docs.rs/egui_plot), [repo](https://github.com/emilk/egui_plot)):
  replaces the hand-rolled `Painter::line` sparkline with axes, hover
  tooltips and zoom for the decode/prefill charts; also useful for VRAM/RAM
  history bars.
- **Tables & grids**: `egui_extras::Table`/`Grid` gained stripe styling and
  cell margins in 0.38 — the Run-tab options grid can use the built-in
  striping instead of custom frames.
- **Accessibility**: egui 0.35+ has first-class AccessKit support (input
  widgets need accessible names — `Ui::label_inputs_by`). Worth doing during
  the restyle since widgets get reworked anyway.

## 3. Layout proposals for this app

Current: top bar (title + command combo + Start/Stop + status) over a central
panel with four top tabs.

Proposed (two candidate directions; pick one before implementing):

**A. Sidebar app (recommended for a settings-heavy tool):**
- `Panel::left` (~200 px, collapsible): app mark + icon nav
  (Run / Terminal / Dashboard / Settings), engine state pill at the bottom.
- Slim top bar: context title + command picker + Start/Stop (primary,
  accent-colored when idle→running).
- `Panel::bottom` status strip: status text, pid, engine version, latest
  decode tok/s, VRAM used/total — persistent, no tab needed.
- Content area keeps the existing tab bodies, restyled as cards.

**B. Keep top tabs, polish in place:**
- Move Start/Stop + status into a dedicated right-aligned cluster with an
  accent button; add a bottom status panel; card-ify the dashboard.
- Lower risk, smaller visual payoff.

Reference points (real apps / canonical examples):
- [egui demo app](https://www.egui.rs/) — canonical egui styling reference
  (dark theme, cards, tables, plot).
- [RustDesk](https://github.com/rustdesk/rustdesk) — production egui app:
  sidebar nav, icon buttons, dark theme.
- [eframe_template](https://github.com/emilk/eframe_template) — clean
  starting scaffold; our `App::logic`/`App::ui` split already matches it.
- Zed (gpui) and Lapce (Floem) are *not* egui, but worth skimming for
  developer-tool layout ideas (dense info, muted chrome, accent-on-hover).
- [egui-rad-builder](https://github.com/timschmidt/egui-rad-builder) —
  live layout prototyping tool; useful for iterating the new layout fast.

## 4. App-specific restyle checklist (when we do it)

- [ ] Decide direction A vs B; sketch before coding.
- [ ] Global style pass: spacing scale, corner radius, dark-first theme,
      accent color constant (one place: a small `theme.rs`).
- [ ] Icon+label buttons for Start (accent green) / Stop (semantic red);
      emoji or icon font — decide and stay consistent.
- [ ] Bottom status panel (engine state, pid, version, tok/s, VRAM).
- [ ] Dashboard: `egui_plot` charts, striped stat cards, consistent units
      (MiB everywhere; current cards mix "MB" strings from the engine with
      MiB values — unify).
- [ ] Terminal tab: monospace font set explicitly, subtle row striping,
      stderr color already OK; consider copy-selection support.
- [ ] Run tab: keep CollapsingHeader sections; open state per user action
      should persist in settings (currently hardcoded open for Model/Hardware).
- [ ] Settings tab: group into framed sections; "Check version" result shown
      as plain text (version-agnostic since 2026-12-18 — do not re-add
      target-version coloring).
- [ ] Accessible names on all inputs; test with a screen reader once.
- [ ] Verify against `cargo build` in the user sandbox (no builds here).

## 5. Sources

- [egui](https://github.com/emilk/egui) / [egui.rs demo](https://www.egui.rs/)
- [egui CHANGELOG](https://github.com/emilk/egui/blob/master/CHANGELOG.md)
  (0.35 accessibility + theme plugins, 0.37 emoji/glyphs + completion
  popups, 0.38 table/grid styling)
- [egui_plot](https://github.com/emilk/egui_plot)
- [egui style docs](https://docs.rs/egui/latest/egui/style/index.html)
- [Building Beautiful and Intuitive GUIs with Rust and egui](https://triophore.com/blog/building-beautiful-and-intuitive-guis-with-rust-and-egui/)
- [UI design principles — Visual Hierarchy](https://visualhierarchy.co/ui-design-principles-and-guidelines),
  [7 must-know principles](https://www.kaarwan.com/blog/ui-ux-design/ui-design-simplified-7-must-know-principles-stunning-interfaces?id=1021)
- [RustDesk](https://github.com/rustdesk/rustdesk),
  [eframe_template](https://github.com/emilk/eframe_template)
