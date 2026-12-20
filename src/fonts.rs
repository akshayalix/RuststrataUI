//! Bundled OFL fonts (UI_IMPULSE.md §1.2): Chakra Petch is the UI/display
//! face, JetBrains Mono the data face. Official releases, SIL Open Font
//! License 1.1 (licenses in `assets/fonts/`).
//!
//! egui has no per-widget font weight, so every weight the role scale uses is
//! registered as its own `FontFamily::Name` family; `theme.rs` maps the text
//! roles onto them. egui's built-in fonts are kept as fallbacks so glyphs the
//! two faces lack (geometric shapes, CJK, emoji) still render.

use std::sync::Arc;

use egui::{FontData, FontDefinitions, FontFamily};

const CHAKRA_REGULAR_DATA: &[u8] = include_bytes!("../assets/fonts/ChakraPetch-Regular.ttf");
const CHAKRA_SEMIBOLD_DATA: &[u8] = include_bytes!("../assets/fonts/ChakraPetch-SemiBold.ttf");
const CHAKRA_BOLD_DATA: &[u8] = include_bytes!("../assets/fonts/ChakraPetch-Bold.ttf");
const JBM_REGULAR_DATA: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf");
const JBM_MEDIUM_DATA: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono-Medium.ttf");
const JBM_BOLD_DATA: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono-Bold.ttf");

/// Family keys registered by [`install`]; `theme.rs` builds `FontFamily::Name`
/// from these.
pub const CHAKRA: &str = "chakra";
pub const CHAKRA_SEMIBOLD: &str = "chakra-semibold";
pub const CHAKRA_BOLD: &str = "chakra-bold";
pub const JBM: &str = "jbm";
pub const JBM_MEDIUM: &str = "jbm-medium";
pub const JBM_BOLD: &str = "jbm-bold";

/// Install the bundled fonts into `ctx`.
pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    fonts.font_data.insert(
        CHAKRA.to_owned(),
        Arc::new(FontData::from_static(CHAKRA_REGULAR_DATA)),
    );
    fonts.font_data.insert(
        CHAKRA_SEMIBOLD.to_owned(),
        Arc::new(FontData::from_static(CHAKRA_SEMIBOLD_DATA)),
    );
    fonts.font_data.insert(
        CHAKRA_BOLD.to_owned(),
        Arc::new(FontData::from_static(CHAKRA_BOLD_DATA)),
    );
    fonts.font_data.insert(
        JBM.to_owned(),
        Arc::new(FontData::from_static(JBM_REGULAR_DATA)),
    );
    fonts.font_data.insert(
        JBM_MEDIUM.to_owned(),
        Arc::new(FontData::from_static(JBM_MEDIUM_DATA)),
    );
    fonts.font_data.insert(
        JBM_BOLD.to_owned(),
        Arc::new(FontData::from_static(JBM_BOLD_DATA)),
    );

    // Primary faces first in their generic families; egui's built-ins stay
    // behind them as fallbacks.
    if let Some(list) = fonts.families.get_mut(&FontFamily::Proportional) {
        list.insert(0, CHAKRA.to_owned());
    }
    if let Some(list) = fonts.families.get_mut(&FontFamily::Monospace) {
        list.insert(0, JBM.to_owned());
    }

    // Weight-specific families (egui cannot pick a weight within a family).
    // Each falls back to its regular face so a missing glyph degrades in
    // weight instead of showing tofu.
    fonts.families.insert(
        FontFamily::Name(CHAKRA_SEMIBOLD.into()),
        vec![CHAKRA_SEMIBOLD.to_owned(), CHAKRA.to_owned()],
    );
    fonts.families.insert(
        FontFamily::Name(CHAKRA_BOLD.into()),
        vec![CHAKRA_BOLD.to_owned(), CHAKRA.to_owned()],
    );
    fonts.families.insert(
        FontFamily::Name(JBM_MEDIUM.into()),
        vec![JBM_MEDIUM.to_owned(), JBM.to_owned()],
    );
    fonts.families.insert(
        FontFamily::Name(JBM_BOLD.into()),
        vec![JBM_BOLD.to_owned(), JBM.to_owned()],
    );

    ctx.set_fonts(fonts);
}