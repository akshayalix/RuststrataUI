//! The Impulse "hud" design language translated to egui (UI_IMPULSE.md).
//!
//! Dark tactical HUD: near-black green-tinted surfaces, one accent (lime by
//! default, user-selectable in Settings — see [`Accent`]), uppercase tracked
//! Chakra Petch display type, monospace values, hairline borders, zero corner
//! radius, no glow/blur/animation. [`apply`] installs the fonts, the §1.2
//! text-role scale, surfaces and 4px-grid spacing; call it once at startup
//! (the app does so on its first frame), then [`set_accent`] for the saved
//! accent hue.
//!
//! The color palette and role scale are the complete §1.1/§1.2 design system;
//! a few tokens and roles are reserved for upcoming controls (badges, callouts,
//! modals, multi-series charts, hero stats), hence the module-wide allowance.

#![allow(dead_code)]

use egui::{Color32, CornerRadius, FontFamily, FontId, Margin, RichText, Stroke, TextStyle};
use egui::style::WidgetVisuals;

use crate::fonts;

// ---------------------------------------------------------------------------
// §1.1 color tokens
// ---------------------------------------------------------------------------

/// Surfaces, text ramp, hairlines, interaction washes and semantic tones.
pub mod color {
    use egui::Color32;

    /// Surfaces (page → panel → popover, each slightly lighter).
    pub const STAGE_BASE: Color32 = Color32::from_rgb(0x07, 0x07, 0x06);
    pub const PANEL_FILL: Color32 = Color32::from_rgb(0x09, 0x0a, 0x09);
    pub const POP_FILL: Color32 = Color32::from_rgb(0x0b, 0x0b, 0x0a);
    /// Recessed areas (terminals, code blocks).
    pub const SUNKEN: Color32 = Color32::from_rgba_unmultiplied_const(0x00, 0x00, 0x00, 0x50);
    /// Modal backdrop (~75% black).
    pub const SCRIM: Color32 = Color32::from_rgba_unmultiplied_const(0x07, 0x07, 0x06, 0xbf);

    /// Text ramp (four strengths).
    pub const TEXT_1: Color32 = Color32::from_rgb(0xe8, 0xe9, 0xec);
    pub const TEXT_2: Color32 = Color32::from_rgba_unmultiplied_const(0xff, 0xff, 0xff, 0xa5);
    pub const TEXT_3: Color32 = Color32::from_rgba_unmultiplied_const(0xff, 0xff, 0xff, 0x73);
    pub const TEXT_4: Color32 = Color32::from_rgba_unmultiplied_const(0xff, 0xff, 0xff, 0x45);

    /// Hairline strokes and interaction washes.
    pub const STROKE_1: Color32 = Color32::from_rgba_unmultiplied_const(0xff, 0xff, 0xff, 0x12);
    pub const STROKE_2: Color32 = Color32::from_rgba_unmultiplied_const(0xff, 0xff, 0xff, 0x22);
    pub const STROKE_3: Color32 = Color32::from_rgba_unmultiplied_const(0xff, 0xff, 0xff, 0x32);
    pub const HOVER: Color32 = Color32::from_rgba_unmultiplied_const(0xff, 0xff, 0xff, 0x10);
    pub const SELECTED: Color32 = Color32::from_rgba_unmultiplied_const(0xff, 0xff, 0xff, 0x17);

    /// Semantic tones (§1.1): base fill / hover fill / soft tinted fill /
    /// tinted edge. `ink` (tone-colored text on dark) equals `base` for every
    /// tone, so it is not repeated here. The accent tone is *not* here — it
    /// is user-selectable at runtime (see [`Accent`] below).
    pub const SUCCESS: Color32 = Color32::from_rgb(0x4a, 0xc7, 0x77);
    pub const SUCCESS_HOVER: Color32 = Color32::from_rgb(0x59, 0xd4, 0x83);
    pub const SUCCESS_SOFT: Color32 = Color32::from_rgba_unmultiplied_const(0x4a, 0xc7, 0x77, 0x25);
    pub const SUCCESS_EDGE: Color32 = Color32::from_rgba_unmultiplied_const(0x4a, 0xc7, 0x77, 0x5c);

    pub const WARNING: Color32 = Color32::from_rgb(0xff, 0xb3, 0x34);
    pub const WARNING_HOVER: Color32 = Color32::from_rgb(0xff, 0xc6, 0x73);
    pub const WARNING_SOFT: Color32 = Color32::from_rgba_unmultiplied_const(0xff, 0xb3, 0x34, 0x20);
    pub const WARNING_EDGE: Color32 = Color32::from_rgba_unmultiplied_const(0xff, 0xb3, 0x34, 0x5c);

    pub const DANGER: Color32 = Color32::from_rgb(0xfc, 0x58, 0x55);
    pub const DANGER_HOVER: Color32 = Color32::from_rgb(0xff, 0x71, 0x6b);
    pub const DANGER_SOFT: Color32 = Color32::from_rgba_unmultiplied_const(0xfc, 0x58, 0x55, 0x25);
    pub const DANGER_EDGE: Color32 = Color32::from_rgba_unmultiplied_const(0xfc, 0x58, 0x55, 0x5c);

    pub const INFO: Color32 = Color32::from_rgb(0x38, 0xb8, 0xf6);
    pub const INFO_HOVER: Color32 = Color32::from_rgb(0x54, 0xc4, 0xff);
    pub const INFO_SOFT: Color32 = Color32::from_rgba_unmultiplied_const(0x38, 0xb8, 0xf6, 0x25);
    pub const INFO_EDGE: Color32 = Color32::from_rgba_unmultiplied_const(0x38, 0xb8, 0xf6, 0x5c);

    /// Chart series 1-8 (§1.1).
    pub const CHART: [Color32; 8] = [
        Color32::from_rgb(0x3f, 0xbe, 0x91),
        Color32::from_rgb(0x00, 0xb9, 0xd0),
        Color32::from_rgb(0x6b, 0xa7, 0xf4),
        Color32::from_rgb(0xb2, 0x91, 0xe9),
        Color32::from_rgb(0xde, 0x82, 0xb7),
        Color32::from_rgb(0xeb, 0x83, 0x73),
        Color32::from_rgb(0xd3, 0x98, 0x38),
        Color32::from_rgb(0x9a, 0xb0, 0x4b),
    ];
}

// ---------------------------------------------------------------------------
// §1.1 accent: a runtime-selectable hue (Settings → Color / Accent)
// ---------------------------------------------------------------------------

/// The default accent base (lime) — used when the saved settings name is
/// empty or unknown.
pub const DEFAULT_BASE: Color32 = Color32::from_rgb(0xc6, 0xff, 0x3d);

/// Selectable accent hues as `(saved name, base fill)`. The order is the
/// swatch display order in Settings; the last entry (lime) is the default,
/// and [`DEFAULT_BASE`] is the fallback for unknown saved names.
pub const ACCENT_OPTIONS: [(&str, Color32); 6] = [
    ("Violet", Color32::from_rgb(0x8a, 0x7b, 0xff)),
    ("Cyan", Color32::from_rgb(0x3d, 0xd6, 0xff)),
    ("Orange", Color32::from_rgb(0xff, 0x9a, 0x3d)),
    ("Green", Color32::from_rgb(0x3d, 0xff, 0x8a)),
    ("Pink", Color32::from_rgb(0xff, 0x5c, 0xa5)),
    ("Lime", DEFAULT_BASE),
];

/// The resolved accent palette, derived from the chosen base hue via
/// [`from_base`] (or [`resolve`] from the saved name) and re-derived whenever
/// the user picks a swatch in Settings.
///
/// Every offered hue is bright enough for black text/foreground on it — the
/// darkest, violet `#8A7BFF`, still measures ≈6:1 against black — so `fg` is
/// black for all of them.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Accent {
    /// Base fill: brand dot, START button, selected nav marker, sparkline
    /// curve + dot, checkbox fill, and (via [`set_accent`]) the link color.
    pub base: Color32,
    /// Base lightened 15% toward white (hover states).
    pub hover: Color32,
    /// ~18% alpha tint of base (soft washes).
    pub soft: Color32,
    /// ~36% alpha tint of base (accent edges).
    pub edge: Color32,
    /// Foreground drawn on [`Accent::base`] fills: always black.
    pub fg: Color32,
    /// ~15% alpha tint of base (sparkline area fill).
    pub chart_area: Color32,
}

/// Alpha-tint `base` without shifting its hue.
fn tint(base: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), alpha)
}

/// Lighten `base` toward white by `t` (0..1), per channel.
fn lighten(base: Color32, t: f32) -> Color32 {
    let up = |c: u8| (c as f32 + (255.0 - c as f32) * t).round() as u8;
    Color32::from_rgb(up(base.r()), up(base.g()), up(base.b()))
}

/// Derive the full palette from a single hue.
pub fn from_base(base: Color32) -> Accent {
    Accent {
        base,
        hover: lighten(base, 0.15),
        soft: tint(base, 0x2e),
        edge: tint(base, 0x5c),
        fg: Color32::BLACK,
        chart_area: tint(base, 0x26),
    }
}

/// Resolve a saved accent name (trimmed, case-insensitive) to the palette.
/// Empty or unknown names fall back to the default lime.
pub fn resolve(name: &str) -> Accent {
    let base = ACCENT_OPTIONS
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(name.trim()))
        .map_or(DEFAULT_BASE, |(_, base)| *base);
    from_base(base)
}

/// Apply the accent to the visuals [`apply`] can only set from a static
/// default: egui's built-in link color. Call after [`apply`] with the resolved
/// accent — once at startup, and again whenever a swatch is picked.
pub fn set_accent(ctx: &egui::Context, accent: &Accent) {
    ctx.all_styles_mut(|style| {
        style.visuals.hyperlink_color = accent.base;
    });
}

// ---------------------------------------------------------------------------
// §1.2 typography: font helpers + text roles
// ---------------------------------------------------------------------------

/// `TextStyle::Name` keys for the §1.2 role scale (registered in [`apply`]).
pub mod role {
    pub const EYEBROW: &str = "eyebrow";
    pub const META: &str = "meta";
    pub const TAG: &str = "tag";
    pub const FIELD: &str = "field";
    pub const HINT: &str = "hint";
    pub const CODE: &str = "code";
    pub const NAME: &str = "name";
    pub const GROUP: &str = "group";
    pub const LABEL: &str = "label";
    pub const HEADING: &str = "heading";
    pub const LEAD: &str = "lead";
    pub const TITLE: &str = "title";
    pub const HEADLINE: &str = "headline";
    pub const DISPLAY: &str = "display";
    pub const FIGURE: &str = "figure";
}

/// JetBrains Mono at `size` (regular weight — the monospace family primary).
pub fn mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

/// JetBrains Mono Bold at `size` (for painter-drawn text / inline values).
pub fn mono_bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(fonts::JBM_BOLD.into()))
}

/// Chakra Petch Bold at `size` (for painter-drawn display text).
pub fn ui_bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(fonts::CHAKRA_BOLD.into()))
}

// Each role builder bakes the role's tracking (em × size, in points) and
// color. Roles the brief marks UPPER are uppercased here, since egui has no
// `text-transform`.

/// eyebrow — 10.5 / 500 mono, uppercase (sidebar / section eyebrows).
pub fn eyebrow(text: impl Into<String>) -> RichText {
    RichText::new(text.into().to_uppercase())
        .text_style(TextStyle::Name(role::EYEBROW.into()))
        .color(color::TEXT_3)
}

/// meta — 11 / 500 mono, uppercase (counts, status-bar text, readings).
pub fn meta(text: impl Into<String>) -> RichText {
    RichText::new(text.into().to_uppercase())
        .text_style(TextStyle::Name(role::META.into()))
        .color(color::TEXT_3)
}

/// tag — 10.5 / 700 mono, uppercase, accent (badges). `accent` is the base
/// hue of the resolved accent palette (see [`Accent`]).
pub fn tag(text: impl Into<String>, accent: Color32) -> RichText {
    RichText::new(text.into().to_uppercase())
        .text_style(TextStyle::Name(role::TAG.into()))
        .color(accent)
}

/// field — 12.5 / 400 mono (input text).
pub fn field(text: impl Into<String>) -> RichText {
    RichText::new(text.into())
        .text_style(TextStyle::Name(role::FIELD.into()))
        .color(color::TEXT_1)
}

/// hint — 11 / 400 mono (hints, descriptions).
pub fn hint(text: impl Into<String>) -> RichText {
    RichText::new(text.into())
        .text_style(TextStyle::Name(role::HINT.into()))
        .color(color::TEXT_4)
}

/// code — 12 / 500 mono (raw JSON / log).
pub fn code(text: impl Into<String>) -> RichText {
    RichText::new(text.into())
        .text_style(TextStyle::Name(role::CODE.into()))
        .color(color::TEXT_1)
}

/// body — 14 / 400 UI (paragraphs).
pub fn body(text: impl Into<String>) -> RichText {
    RichText::new(text.into())
        .text_style(TextStyle::Body)
        .color(color::TEXT_1)
}

/// name — 14 / 600 UI, uppercase (row names, connection values).
pub fn name(text: impl Into<String>) -> RichText {
    RichText::new(text.into().to_uppercase())
        .text_style(TextStyle::Name(role::NAME.into()))
        .color(color::TEXT_1)
}

/// group — 13 / 700 UI, uppercase, 0.16em tracking (section titles).
pub fn group(text: impl Into<String>) -> RichText {
    RichText::new(text.into().to_uppercase())
        .text_style(TextStyle::Name(role::GROUP.into()))
        .color(color::TEXT_2)
        .extra_letter_spacing(2.08) // 0.16em × 13px
}

/// label — 12.5 / 700 UI, uppercase, 0.14em tracking (field labels).
pub fn label(text: impl Into<String>) -> RichText {
    RichText::new(text.into().to_uppercase())
        .text_style(TextStyle::Name(role::LABEL.into()))
        .color(color::TEXT_2)
        .extra_letter_spacing(1.75) // 0.14em × 12.5px
}

/// heading — 13 / 700 UI, uppercase, 0.16em tracking (brand wordmark).
pub fn heading(text: impl Into<String>) -> RichText {
    RichText::new(text.into().to_uppercase())
        .text_style(TextStyle::Name(role::HEADING.into()))
        .color(color::TEXT_1)
        .extra_letter_spacing(2.08) // 0.16em × 13px
}

/// lead — 16 / 700 UI, uppercase, 0.1em tracking (lead lines).
pub fn lead(text: impl Into<String>) -> RichText {
    RichText::new(text.into().to_uppercase())
        .text_style(TextStyle::Name(role::LEAD.into()))
        .color(color::TEXT_1)
        .extra_letter_spacing(1.6) // 0.1em × 16px
}

/// title — 20 / 700 UI, uppercase, 0.1em tracking (page titles).
pub fn title(text: impl Into<String>) -> RichText {
    RichText::new(text.into().to_uppercase())
        .text_style(TextStyle::Name(role::TITLE.into()))
        .color(color::TEXT_1)
        .extra_letter_spacing(2.0) // 0.1em × 20px
}

/// headline — 24 / 700 UI, uppercase, 0.08em tracking (game title, clock).
pub fn headline(text: impl Into<String>) -> RichText {
    RichText::new(text.into().to_uppercase())
        .text_style(TextStyle::Name(role::HEADLINE.into()))
        .color(color::TEXT_1)
        .extra_letter_spacing(1.92) // 0.08em × 24px
}

/// display — 56 / 700 UI, uppercase, 0.04em tracking (hero title).
pub fn display(text: impl Into<String>) -> RichText {
    RichText::new(text.into().to_uppercase())
        .text_style(TextStyle::Name(role::DISPLAY.into()))
        .color(color::TEXT_1)
        .extra_letter_spacing(2.24) // 0.04em × 56px
}

/// figure — 42 / 700 mono (big stat numbers).
pub fn figure(text: impl Into<String>) -> RichText {
    RichText::new(text.into())
        .text_style(TextStyle::Name(role::FIGURE.into()))
        .color(color::TEXT_1)
}

// ---------------------------------------------------------------------------
// apply
// ---------------------------------------------------------------------------

/// Install fonts, the §1.2 role text styles, Impulse surfaces / hairlines /
/// zero radius, and 4px-grid spacing. Call once at startup.
pub fn apply(ctx: &egui::Context) {
    fonts::install(ctx);

    ctx.all_styles_mut(|style| {
        // --- §1.2 text roles -------------------------------------------------
        let prop = FontFamily::Proportional;
        let mono = FontFamily::Monospace;
        let chakra_semibold = FontFamily::Name(fonts::CHAKRA_SEMIBOLD.into());
        let chakra_bold = FontFamily::Name(fonts::CHAKRA_BOLD.into());
        let jbm_medium = FontFamily::Name(fonts::JBM_MEDIUM.into());
        let jbm_bold = FontFamily::Name(fonts::JBM_BOLD.into());

        // Built-in styles mapped to the closest role.
        style
            .text_styles
            .insert(TextStyle::Heading, FontId::new(20.0, chakra_bold.clone()));
        style.text_styles.insert(TextStyle::Body, FontId::new(14.0, prop.clone()));
        style
            .text_styles
            .insert(TextStyle::Monospace, FontId::new(12.5, mono.clone()));
        style
            .text_styles
            .insert(TextStyle::Button, FontId::new(12.5, chakra_bold.clone()));
        style
            .text_styles
            .insert(TextStyle::Small, FontId::new(11.0, prop.clone()));

        // §1.2 role scale.
        style.text_styles.insert(
            TextStyle::Name(role::EYEBROW.into()),
            FontId::new(10.5, jbm_medium.clone()),
        );
        style.text_styles.insert(
            TextStyle::Name(role::META.into()),
            FontId::new(11.0, jbm_medium.clone()),
        );
        style.text_styles.insert(
            TextStyle::Name(role::TAG.into()),
            FontId::new(10.5, jbm_bold.clone()),
        );
        style
            .text_styles
            .insert(TextStyle::Name(role::FIELD.into()), FontId::new(12.5, mono.clone()));
        style
            .text_styles
            .insert(TextStyle::Name(role::HINT.into()), FontId::new(11.0, mono.clone()));
        style.text_styles.insert(
            TextStyle::Name(role::CODE.into()),
            FontId::new(12.0, jbm_medium.clone()),
        );
        style.text_styles.insert(
            TextStyle::Name(role::NAME.into()),
            FontId::new(14.0, chakra_semibold.clone()),
        );
        style.text_styles.insert(
            TextStyle::Name(role::GROUP.into()),
            FontId::new(13.0, chakra_bold.clone()),
        );
        style.text_styles.insert(
            TextStyle::Name(role::LABEL.into()),
            FontId::new(12.5, chakra_bold.clone()),
        );
        style.text_styles.insert(
            TextStyle::Name(role::HEADING.into()),
            FontId::new(13.0, chakra_bold.clone()),
        );
        style.text_styles.insert(
            TextStyle::Name(role::LEAD.into()),
            FontId::new(16.0, chakra_bold.clone()),
        );
        style.text_styles.insert(
            TextStyle::Name(role::TITLE.into()),
            FontId::new(20.0, chakra_bold.clone()),
        );
        style.text_styles.insert(
            TextStyle::Name(role::HEADLINE.into()),
            FontId::new(24.0, chakra_bold.clone()),
        );
        style.text_styles.insert(
            TextStyle::Name(role::DISPLAY.into()),
            FontId::new(56.0, chakra_bold.clone()),
        );
        style.text_styles.insert(
            TextStyle::Name(role::FIGURE.into()),
            FontId::new(42.0, jbm_bold.clone()),
        );

        // --- §1.1 surfaces, hairlines, zero radius ---------------------------
        let v = &mut style.visuals;
        v.dark_mode = true;
        v.panel_fill = color::PANEL_FILL;
        v.window_fill = color::PANEL_FILL; // menus / combos / tooltips
        v.faint_bg_color = color::POP_FILL;
        // Recessed: text-edit / scrollbar / terminal backgrounds.
        v.extreme_bg_color = color::SUNKEN;
        v.selection.bg_fill = color::SELECTED;
        // Default hue; `set_accent` overrides this with the saved accent
        // right after `apply` (startup) and on every swatch pick.
        v.hyperlink_color = DEFAULT_BASE;
        v.warn_fg_color = color::WARNING;
        v.error_fg_color = color::DANGER;
        v.window_corner_radius = CornerRadius::ZERO;
        v.menu_corner_radius = CornerRadius::ZERO;
        // No shadows anywhere (panels and bars are flat; only popovers would
        // carry one, and we suppress those too).
        v.window_shadow = egui::Shadow::NONE;
        v.popup_shadow = egui::Shadow::NONE;

        // Widget state visuals: hairline strokes, zero radius, wash fills.
        // `noninteractive.fg_stroke` is egui's "normal text color".
        let zero = CornerRadius::ZERO;
        let hair1 = Stroke::new(1.0, color::STROKE_1);
        let hair2 = Stroke::new(1.0, color::STROKE_2);
        let fg = Stroke::new(1.0, color::TEXT_1);

        v.widgets.noninteractive = WidgetVisuals {
            bg_fill: color::PANEL_FILL,
            weak_bg_fill: Color32::TRANSPARENT,
            bg_stroke: hair1,
            corner_radius: zero,
            fg_stroke: fg,
            expansion: 0.0,
        };
        v.widgets.inactive = WidgetVisuals {
            bg_fill: color::PANEL_FILL,
            weak_bg_fill: Color32::TRANSPARENT, // buttons at rest: no fill
            bg_stroke: hair1,                    // hairline border at rest
            corner_radius: zero,
            fg_stroke: fg,
            expansion: 0.0,
        };
        v.widgets.hovered = WidgetVisuals {
            bg_fill: color::HOVER,
            weak_bg_fill: color::HOVER,
            bg_stroke: hair2,
            corner_radius: zero,
            fg_stroke: fg,
            expansion: 0.0,
        };
        v.widgets.active = WidgetVisuals {
            bg_fill: color::SELECTED,
            weak_bg_fill: color::SELECTED,
            bg_stroke: hair2,
            corner_radius: zero,
            fg_stroke: fg,
            expansion: 0.0,
        };
        v.widgets.open = WidgetVisuals {
            bg_fill: color::SELECTED,
            weak_bg_fill: color::SELECTED,
            bg_stroke: hair2,
            corner_radius: zero,
            fg_stroke: fg,
            expansion: 0.0,
        };

        // --- §1.3 spacing on the 4px grid ------------------------------------
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.window_margin = Margin::same(16);
        style.spacing.menu_margin = Margin::same(8);
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
    });
}
