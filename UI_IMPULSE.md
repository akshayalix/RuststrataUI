# UI_IMPULSE.md — the Impulse design language, translated to egui

> Research notes gathered 2026-12-20 from `ref/impulse/` (a Windows game-trainer
> client, **GPL-3.0**, built on GPUI + a custom `tweak-theme`/`tweak-ui` kit).
> This is the brief to implement the look the user picked. Nothing here is
> implemented yet. Stack stays **egui/eframe 0.38** (decision unchanged).
>
> Impulse is *not* egui, so nothing is copied: this document translates its
> **design language** (tokens, typography, layout, component recipes) into egui
> mechanisms. See §0 for the licensing rules that follow from that.

---

## 0. What Impulse is, and the licensing rules

- Impulse = a native GPUI shell (`crates/shell`) + a Vue 3 web panel
  (`web/panel`) that **share one token system** (`tweak-theme`: Oklch colors,
  presets, knobs). The desktop screenshots and the panel use the same "hud"
  preset — that preset is the look to reproduce.
- **Impulse is GPL-3.0. This repo is MIT.** Therefore:
  - **Do not copy any code, SVG icons, or assets from `ref/impulse/` into
    `src/`.** Re-implement the look from scratch (design ideas are not
    copyrightable; their code is).
  - **Fonts are OFL-1.1** (Chakra Petch, Exo 2, JetBrains Mono — the OFL files
    ship beside them in `ref/impulse/crates/shell/assets/fonts/OFL-*.txt`).
    Bundling them is fine, but download the official OFL copies (Google Fonts /
    JetBrains releases), **not** the copies inside the GPL repo.
  - Impulse's icons are Lucide-style; Lucide is **ISC** (usable with
    attribution). Prefer drawing our own few glyphs (play/stop/gear/terminal/
    gauge) or embedding Lucide SVGs from the official Lucide repo.
- `ref/` is reference-only: it is gitignored (see `.gitignore`), never
  committed, never linked from `src/`.

## 1. The target look: Impulse's "hud" preset

Source of truth: `ref/impulse/web/panel/src/session/demo-theme.json` (preset
`"hud"`, the default; 774 lines, four presets total) + the desktop screenshots
(`ref/impulse/.github/media/desktop.webp`, `cover.webp`).

The aesthetic in one line: **a dark tactical HUD — near-black green-tinted
surfaces, one lime accent, uppercase letter-spaced display type, monospace
values, hairline borders, zero corner radius, zero glow/blur/animation.**

### 1.1 Color tokens (preset `hud`)

Surfaces (page → panel → popover, each slightly lighter):

| Token | Value | Role |
|---|---|---|
| `--stage-base` | `#070706` | page background behind panels |
| `--panel-fill` | `#090a09` | panels / bars / cards |
| `--pop-fill` | `#0b0b0a` | popovers / dropdowns / dialogs |
| `--sunken` | `#00000050` | recessed areas (terminals, code) |
| `--scrim` | `#070706bf` | modal backdrop (~75% black) |

Text ramp (four strengths):

| Token | Value | Role |
|---|---|---|
| `--text-1` | `#e8e9ec` | primary text |
| `--text-2` | `#ffffffa5` | secondary (~65%) |
| `--text-3` | `#ffffff73` | muted (~45%) |
| `--text-4` | `#ffffff45` | weak (~27%) |

Hairline strokes and interaction washes:

| Token | Value | Role |
|---|---|---|
| `--stroke-1` | `#ffffff12` | row separators, panel borders (~7%) |
| `--stroke-2` | `#ffffff22` | inputs, popovers (~13%) |
| `--stroke-3` | `#ffffff32` | stronger edges (~20%) |
| `--hover` | `#ffffff10` | hover wash (~6%) |
| `--selected` | `#ffffff17` | selected-row wash (~9%) |

Every semantic **tone** follows one rule — seven members each:
`base` (fill), `hover` (fill hover), `fg` (text on a base-filled control),
`ink` (tone-colored text on dark), `soft` (tinted fill ~18-25%),
`soft-hover` (~24-32%), `edge` (tinted border ~36%):

| Tone | base | hover | ink | soft | edge |
|---|---|---|---|---|---|
| accent | `#c6ff3d` | `#cdff65` | `#c6ff3d` | `#c6ff3d2e` | `#c6ff3d5c` |
| success | `#4ac777` | `#59d483` | `#4ac777` | `#4ac77725` | `#4ac7775c` |
| warning | `#ffb334` | `#ffc673` | `#ffb334` | `#ffb33420` | `#ffb3345c` |
| danger | `#fc5855` | `#ff716b` | `#fc5855` | `#fc585525` | `#fc58555c` |
| info | `#38b8f6` | `#54c4ff` | `#38b8f6` | `#38b8f625` | `#38b8f65c` |
| neutral | `#e8e9ec` | `#e8e9ece0` | `#e8e9ec` | `#ffffff15` | `#ffffff22` |

`accent-fg` is `#000000` — lime fills always carry **black** text.
Chart series 1-8: `#3fbe91 #00b9d0 #6ba7f4 #b291e9 #de82b7 #eb8373 #d39838
#9ab04b`. Shadows: only popovers (`0px 16px 40px -12px #00000073`); panels and
bars have **none**. The `hud-light` preset (same lime, white surfaces, darker
semantics) and a rounded periwinkle `web` preset exist but are not the target.

### 1.2 Typography

Faces (bundled in impulse, OFL): **Chakra Petch** (UI/display), **JetBrains
Mono** (all values, labels, code), **Exo 2** (Cyrillic fallback only).
Stacks: `--font-ui: "Chakra Petch", …, sans-serif`;
`--font-mono: "JetBrains Mono", …, monospace`.

Text is set by **role**, never raw size. The `hud` role scale
(size / weight / family / case / tracking / leading):

| Role | Size | Wt | Family | Case | Tracking | Used for |
|---|---|---|---|---|---|---|
| eyebrow | 10.5 | 500 | mono | UPPER | 0 | sidebar/section eyebrows |
| meta | 11 | 500 | mono | UPPER | 0 | counts, status-bar text, readings |
| tag | 10.5 | 700 | mono | UPPER | 0 | badges |
| field | 12.5 | 400 | mono | — | 0 | input text |
| hint | 11 | 400 | mono | — | 0 | hints, descriptions |
| code | 12 | 500 | mono | — | 0 | raw JSON / log |
| body | 14 | 400 | ui | — | 0 | paragraphs |
| name | 14 | 600 | ui | UPPER | 0 | row names, connection values |
| group | 13 | 700 | ui | UPPER | 0.16em | section titles ("PINNED") |
| label | 12.5 | 700 | ui | UPPER | 0.14em | field labels |
| heading | 13 | 700 | ui | UPPER | 0.16em | brand wordmark |
| lead | 16 | 700 | ui | UPPER | 0.1em | lead lines |
| title | 20 | 700 | ui | UPPER | 0.1em | page titles |
| headline | 24 | 700 | ui | UPPER | 0.08em | game title, session clock |
| display | 56 | 700 | ui | UPPER | 0.04em | hero title |
| figure | 42 | 700 | mono | — | 0 | big stat numbers |

Rules that define the look:
- **Uppercase + wide tracking** on every heading-like role (0.04em-0.22em);
  mono caps for eyebrows/meta/tags. egui has no `text-transform`, so uppercase
  in code; tracking via `RichText::extra_letter_spacing` (0.16em at 13px ≈ 2px).
- **Tabular numbers** everywhere a value ticks (clock, counts, tok/s). egui:
  JetBrains Mono is already monospaced; keep digit strings fixed-width.
- **Zero-padded counts** as mono caps: sections show "01", "02" …
- Numbers and keys read as **keycaps** (`F1`, `NUM 4`, `ENTER`, `CTRL K`):
  small mono text in a hairline box.

### 1.3 Spacing, radii, control sizes, breakpoints

- **4px unit** (`--unit: 4px`); gaps/padding are multiples: 4/6/8/10/12/16/20/24.
- **Radii: 0 everywhere** in `hud` (sm/md/lg/xl/full all `0px`) — sharp corners
  are part of the identity. (The `web` preset rounds 6.4-16px; not the target.)
- Control heights: compact 24 / sm 26 / md 30 / lg 38; control text 11/12/12.5px.
- Breakpoints (panel): sidebar appears ≥900px; two-column sections ≥1280px.
  Desktop shell: header 52px, status bar 30px, sidebar dynamic width,
  window buttons 44px wide, search button 360px (min 220px).

### 1.4 Effects and motion (the restraints)

- **No blur, no backdrop-filter, no glow, no gradients** (the panel's contract
  test fails the build on `backdrop-blur`/`infinite` animations). The only
  gradient-like element is the static brand "pulse" hairline.
- Borders are **hairlines**: 1px `#ffffff12`-`#ffffff22`.
- Shadows only on popovers/dialogs.
- Motion budget: 120ms fade, 180ms slide, nothing else; policies full/reduced/
  none. "Idle is still": no animation while nothing is running.
- State is never color alone: **dot + word** (`● LIVE`, `● IDLE`), badge + word.

### 1.5 Desktop-shell specifics worth borrowing

From `crates/shell/src/root.rs`, `page/status.rs`, `page/header.rs`:
- Window = header (52px, brand + centered search + window buttons) →
  body (sidebar list | content pane) → status bar (30px) stacked; a brand
  "pulse" polyline sits on the header's bottom hairline (14px lead fade-in,
  beat, 160px tail fade-out, 1.5px stroke, accent color).
- Status bar: left = link icons + separator; middle = `● LIVE <game> active/total`
  or `IDLE` (7px accent square dot); right = log toggle with error/warning
  count dots, `HOTKEYS ON/OFF`, `IMPULSE <semver>` (click → changelog).
- Theme knobs the shell exposes (good ideas, optional for us): accent picker
  (legacy presets AMBER `#FFB020`, CYAN `#4DE2FF`, WHITE `#F2F2F2` + custom
  Oklch), presets (`oled`/`web`/base), radius, density (compact/comfortable/
  spacious), mode (dark/light), motion, surface (flat/subtle/glass), stage
  background (plain/grid/image/video), text scale.

## 2. Component recipes (what to build in egui)

| Impulse component | egui recipe |
|---|---|
| Primary button (Start/Launch) | `Button::new(…).fill(accent).stroke(none).corner_radius(0).min_size([h,38])` + black text (`RichText::new(…).color(BLACK)`); hover = `accent-hover` via `Frame::begin` or style `widgets.hovering` |
| Secondary / outline button | `Button::new(…).frame(true).stroke(stroke_2)` with transparent fill; hover wash `--hover` |
| Ghost icon button | frameless `Button` (`.frame(false)`), square `min_size([30,30])`, icon glyph, `text_3` → `text_1` on hover |
| Keycap hint (`ENTER`, `F1`) | `Button::shortcut_text("ENTER")` (right-aligned weak mono) or a hairline `Frame` + mono caps |
| Segmented OFF/ON toggle | two small buttons in one hairline `Frame`; selected half = `accent` fill + black text, other = transparent + `text_3` (impulse's `TwSwitch pair`) |
| List row | `Frame::begin` full-width + inner `horizontal`; hover → `--hover` wash, selected → `--selected`; hairline `stroke_1` separator below; leading 7px square dot/marker; trailing controls right-aligned |
| Section header | hairline-top `Frame` + uppercase tracked Chakra Petch label + zero-padded mono count + collapse chevron (restyled `CollapsingHeader` or custom) |
| Stat card | `Frame` (panel fill, `stroke_1`, radius 0) + eyebrow mono-caps label + mono figure value (`text_1`); optional accent left edge |
| Input field | `TextEdit::singleline` inside hairline `Frame` (`stroke_2`, radius 0, mono text); leading `/` glyph in `accent-ink` for search-like fields |
| Badge | hairline or `soft`-tint `Frame` + mono caps text + optional 7px dot; tone = ink color |
| Callout | `Frame` with `soft`-tone fill + `edge` stroke + icon + title + hint text |
| Dialog / modal | `egui::Window` (or `egui::Modal` if present in 0.38 — verify) with `pop-fill`, `pop-stroke`, pop shadow, scrim behind |
| Toast | skip for first pass; optional later |
| Status strip | `Panel::bottom` (~30px, panel fill, `stroke_1` top hairline): dot + word, pid, version, tok/s, VRAM — all meta role |
| Sidebar | `Panel::left` (fixed ~200-240px, panel fill, right hairline): numbered/icon nav rows, selected = `--selected` wash + accent marker |
| Brand pulse | `Painter`: accent hline segments + 4-point polyline (`[[0,0],[2.6,-4],[5.4,4.4],[7.4,0]]` scaled), over the top bar's bottom edge |
| Sparkline / charts | keep `Painter::line` in accent color (zero-dep) or add `egui_plot` (optional dep) with series colors |

## 3. egui 0.38 mechanisms (verified against source, 2026-12-20)

- **Global theme**: mutate `Style` once at startup — `ctx.all_styles_mut(|s| …)`
  (confirmed in `Style` docs). Fields used: `visuals.panel_fill`,
  `visuals.window_fill`, `visuals.faint_bg_color`, `visuals.extreme_bg_color`,
  `visuals.selection.bg_fill`, `visuals.hyperlink_color`,
  `visuals.widgets.{noninteractive,hovered,active,inactive}.{bg_fill,
  weak_bg_fill,fg_stroke,bg_stroke,rounding,corner_radius}` (`Widgets` has
  those four state visuals — confirmed in `widget_style.rs`),
  `visuals.window_corner_radius`, `visuals.menu_corner_radius`,
  `spacing.*`, `text_styles`. `Visuals::default()` / `Style::default()` are
  constructible with `..Default::default()`. Dark/light later: egui theme
  plugins (`ctx.add_plugin`, `crate::theme::Themes`, `Context::set_theme`) or
  just re-apply on a setting change.
- **Fonts**: `FontDefinitions` (`font_data`, `families`) + `ctx.set_fonts(defs)`
  or `ctx.add_font(…)` (both exist in 0.38 — confirmed in `context.rs`);
  `FontData::from_static(include_bytes!(…))`; insert "Chakra Petch" into
  `FontFamily::Proportional`, "JetBrains Mono" into `FontFamily::Monospace`;
  then set `style.text_styles` to the role sizes (§1.2) and use
  `RichText::text_style(TextStyle::…)` / custom `TextStyle::Name("Meta")`
  entries. `RichText` supports `.extra_letter_spacing(f32)` (tracking),
  `.size`, `.color`, `.monospace()`, `.weak()`, `.strong()`, `.small()`.
- **Per-widget styling**: `Button` builders `.fill() .stroke() .corner_radius()
  .min_size() .small() .frame(bool) .selected(bool) .shortcut_text()
  .left_text() .right_text() .gap() .image_and_text()`; `Frame` builders
  `.fill() .stroke() .corner_radius() .inner_margin() .outer_margin()
  .shadow()` + `Frame::begin(ui)` for hover-dependent fills; `RichText` as
  above. All stable.
- **Experimental (do not use in first pass)**: egui 0.38's class-based widget
  style system (`Classes`/`ClassName`, `ui.widget_style`, `ButtonStyle`,
  `WidgetState`, `StyleArgs`) is real but **feature-gated** behind egui's
  `experimental` feature (`widget_style.rs` header). Evaluate later; the
  stable path above covers everything we need.
- **Layout**: `egui::Panel::{left,top,bottom}` + `CentralPanel` (already the
  0.38 API we use); `ScrollArea`, `Grid`, `CollapsingHeader`, `ComboBox`,
  `Slider`, `Checkbox`, `TextEdit` all restyle via `Style::visuals`.
- **Custom painting**: `ui.painter()` for dots (`circle_filled`), the pulse,
  sparklines, hairlines (`hline`/`line`) — already used in `app.rs`.

## 4. Concrete restyle plan for RuststrataUI

Layout decision this resolves: **UI_RESEARCH.md direction A (sidebar)** —
Impulse's own structure is sidebar + top bar + bottom status strip, so A is
now the concrete recommendation, not just a preference.

```
┌────────────────────────────────────────────────────────────┐
│ ■ RUSTSTRATAUI   [command ▾]              [▶ START] [STOP] │  top bar 52px
├─────────┬──────────────────────────────────────────────────┤
│ 01 RUN  │                                                  │
│ 02 TERM │            content (restyled tabs)               │  sidebar
│ 03 DASH │                                                  │  ~220px
│ 04 SET  │                                                  │
├─────────┴──────────────────────────────────────────────────┤
│ ● RUNNING · pid 4242 · v1.8.5 · 23.4 tok/s · VRAM 6.1/8 GiB│  status 30px
└────────────────────────────────────────────────────────────┘
```

Phases (each a commit; verify in the user's sandbox — no builds here):

1. **`src/theme.rs` + `src/fonts.rs`** — token constants (the §1.1 tables as
   `Color32` consts + a `Theme` struct), font embedding (official OFL copies),
   `apply(ctx)` that sets fonts, `text_styles` roles, visuals (surfaces,
   hairlines, zero radius, spacing on the 4px grid), called once from `main`.
2. **Layout restructure in `app.rs`** — `Panel::left` nav (numbered rows,
   selected wash + accent marker), `Panel::top` (brand mark + pulse, command
   ComboBox, primary Start / outline Stop), `Panel::bottom` status strip
   (state dot + word, pid, engine version, decode tok/s, VRAM), `CentralPanel`
   keeps the four tab bodies.
3. **Run tab** — sections as impulse-style headers (uppercase tracked + mono
   count), arg rows as hairline-separated rows (mono `--flag` left, control
   right), command preview in a sunken mono frame, flags as segmented or
   checkbox-styled consistently.
4. **Terminal tab** — explicit JetBrains Mono, `--sunken` background frame,
   subtle row striping, stderr → `danger`/`warning` ink, sys → `info` ink,
   chat input row with `/` leading glyph.
5. **Dashboard tab** — stat cards as hairline frames (eyebrow label + mono
   figure), sparkline in accent, serve JSON in sunken mono frame, unify units
   to MiB (existing checklist item).
6. **Settings tab** — framed sections, meta-role hints, outline buttons.
7. **Polish** — accessible names on inputs, hover washes everywhere, verify
   zero-radius consistency, remove leftover default-gray egui colors.

Version discipline: this is user-visible → land as **0.2.0** with a
`CHANGELOG.md` entry when implemented (research doc alone stays Unreleased).

## 5. Decisions — confirmed by the user 2026-12-20

1. **Layout: sidebar + top bar + bottom status strip** (direction A, matches
   Impulse). Confirmed.
2. **Accent: lime `#c6ff3d`** (Impulse default; black text on fills).
   Confirmed. Dark-only for now (no light preset requested).
3. **Fonts: bundle official OFL Chakra Petch + JetBrains Mono** (downloaded
   from Google Fonts / JetBrains releases, NOT from the GPL reference repo).
   Confirmed.
4. **Scope: implementation deferred** — the user will start it in a later
   session ("wait, we will start implementations later"). Begin at §4 phase 1.

## 6. Sources

- `ref/impulse/web/panel/src/session/demo-theme.json` — all tokens (4 presets)
- `ref/impulse/web/panel/{BRIEF.md,PLAN.md}`, `src/fonts/fonts.css`, all
  `src/**/*.vue` — component recipes, layout, restraints
- `ref/impulse/crates/shell/src/{root.rs,page/status.rs,page/header.rs,
  settings/appearance.rs,ui/fonts.rs}` — desktop shell structure, knobs, fonts
- `ref/impulse/.github/media/{desktop.webp,cover.webp}` — the look, visually
- `ref/impulse/site/style.css`, `README.md`, `CHANGELOG.md`, `.claude/rules/`
- egui 0.38 source/docs: `style/mod.rs`, `style/widget_style.rs`,
  `containers/frame.rs`, `widgets/button.rs`, `widget_text.rs`, `context.rs`
  (docs.rs + raw.githubusercontent.com, fetched 2026-12-20)
