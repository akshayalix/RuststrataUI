//! Persistent app settings (engine path, per-command argument values, window
//! geometry and tray preferences).
//!
//! Stored as JSON at `%APPDATA%\ruststrata-ui\settings.json`.

use std::{
    collections::BTreeMap,
    fs,
    path::PathBuf,
};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::cli_spec::ArgValue;

/// Last normal-state window placement, saved so the next launch reopens on the
/// same monitor at the same spot.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct WindowPosition {
    /// Outer (frame/top-left) position in physical pixels. On Windows and
    /// Linux physical pixels are unambiguous across monitors with different
    /// scale factors; negative values are normal for monitors left of or
    /// above the primary.
    pub x: i32,
    pub y: i32,
    /// Scale factor of the monitor the window was on when captured. Used on
    /// macOS (which positions windows in logical points) to convert the saved
    /// physical pixels back to logical units at restore time.
    pub scale_factor: f32,
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Settings {
    /// Path to the engine. Empty means "next to the GUI executable":
    /// `rust.exe` first, then `rustingstrata-windows-x86_64.exe`.
    pub engine_path: String,
    /// Per-subcommand argument values, keyed by long flag name.
    /// (The GUI only drives `serve` now; a stale `chat` map or `last_command`
    /// field in older files is ignored — serde skips unknown fields.)
    pub values: BTreeMap<String, BTreeMap<String, ArgValue>>,
    /// Last used window inner size in egui points, `[width, height]`.
    /// Captured only while the window is in its normal state (not maximized,
    /// fullscreen or minimized); `main` restores it before the first frame.
    /// `#[serde(default)]` keeps older settings files (without this field)
    /// loadable.
    #[serde(default)]
    pub window_size: Option<[f32; 2]>,
    /// Last normal-state outer window position (see [`WindowPosition`]).
    /// Captured together with `window_size`; `window::restore_saved_position`
    /// checks it against the currently connected monitors before applying it.
    #[serde(default)]
    pub window_position: Option<WindowPosition>,
    /// When set, closing the window hides RuststrataUI to the system tray
    /// instead of quitting. Off by default; older settings files load false.
    #[serde(default)]
    pub close_to_tray: bool,
    /// Saved accent hue name (one of `theme::ACCENT_OPTIONS`, e.g. `"Violet"`);
    /// empty or unknown means the default lime. Older settings files load it
    /// as empty. Resolved to the full palette in `App::new` via `theme::resolve`.
    #[serde(default)]
    pub accent: String,
    /// Open/closed state of the Run-tab argument sections (section name →
    /// open). Egui's own memory already remembers the state within a session;
    /// this map carries it across restarts. Sections missing here fall back to
    /// the built-in defaults (Model and Hardware open, the rest closed).
    /// `#[serde(default)]` keeps older settings files loadable.
    #[serde(default)]
    pub run_sections_open: BTreeMap<String, bool>,
}

impl Settings {
    pub fn dir() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("ruststrata-ui")
    }

    fn file() -> PathBuf {
        Self::dir().join("settings.json")
    }

    pub fn presets_dir() -> PathBuf {
        Self::dir().join("presets")
    }

    pub fn load() -> Self {
        fs::read_to_string(Self::file())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> Result<()> {
        let dir = Self::dir();
        fs::create_dir_all(&dir)
            .with_context(|| format!("creating config dir {}", dir.display()))?;
        let json = serde_json::to_string_pretty(self)?;
        fs::write(Self::file(), json)
            .with_context(|| format!("writing {}", Self::file().display()))?;
        Ok(())
    }
}

/// The shipped engine filename, before any rename to `rust.exe`.
const ENGINE_RELEASE_NAME: &str = "rustingstrata-windows-x86_64.exe";

/// Resolve the engine executable path: explicit setting, else next to the GUI
/// exe. With an empty setting, `rust.exe` is tried first; if that is not
/// there, fall back to the released name
/// `rustingstrata-windows-x86_64.exe` so a freshly downloaded engine works
/// without renaming.
pub fn resolve_engine_path(setting: &str) -> PathBuf {
    let trimmed = setting.trim();
    if !trimmed.is_empty() {
        return PathBuf::from(trimmed);
    }
    let mut p = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("rust.exe"));
    p.set_file_name("rust.exe");
    if !p.is_file() {
        p.set_file_name(ENGINE_RELEASE_NAME);
    }
    p
}
