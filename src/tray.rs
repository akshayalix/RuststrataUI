//! System tray icon + menu for the close-to-tray feature.
//!
//! The icon is decoded at runtime from the user-supplied `assets/rust.png`
//! (32×32 8-bit RGBA). Windows tray events arrive on the main thread; the
//! global `tray-icon` / `muda` handlers forward them through a channel and wake
//! egui (`Context::request_repaint`), so a hidden window still processes them
//! on its next logic pass.

use std::sync::Arc;

use anyhow::{Context as _, Result};
use crossbeam_channel::Sender;
use egui::Context;
use tray_icon::{
    Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
    menu::{Menu, MenuEvent, MenuEventHandler, MenuItem},
};

/// Menu item ids. Shared with the global `MenuEvent` handler below.
const MENU_SHOW: &str = "ruststrata-ui-tray-show";
const MENU_QUIT: &str = "ruststrata-ui-tray-quit";

/// User actions triggered from the tray icon / its menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayAction {
    Show,
    Quit,
}

/// Keeps the tray icon alive; dropping it removes the icon from the tray.
pub struct Tray {
    _icon: TrayIcon,
}

/// Route tray-icon and tray-menu events into `tx` and wake `ctx`.
///
/// `TrayIconEvent::set_event_handler` only accepts a handler once per process
/// (it uses a `OnceLock`), so this must be called exactly once at startup —
/// before the tray icon is built. `MenuEvent::set_event_handler` replaces any
/// previous handler.
pub fn register_handlers(tx: Sender<TrayAction>, ctx: &Context) {
    let event_tx = tx.clone();
    let event_ctx = ctx.clone();
    TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
        // With `menu_on_left_click(false)`, a left click is ours to handle:
        // restore the window. Double-click is Windows-only and also restores.
        let activate = matches!(
            event,
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } | TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            }
        );
        if activate {
            let _ = event_tx.send(TrayAction::Show);
            event_ctx.request_repaint();
        }
    }));

    let menu_ctx = ctx.clone();
    let handler: MenuEventHandler = Arc::new(move |event: MenuEvent| {
        let action = match event.id.0.as_str() {
            MENU_SHOW => Some(TrayAction::Show),
            MENU_QUIT => Some(TrayAction::Quit),
            _ => None,
        };
        if let Some(action) = action {
            let _ = tx.send(action);
            menu_ctx.request_repaint();
        }
    });
    MenuEvent::set_event_handler(Some(handler));
}

/// Build the tray icon with its Show / Quit menu. Must be called on the main
/// (event-loop) thread — `TrayIcon` is `Rc`-backed and not `Send`.
pub fn create() -> Result<Tray> {
    let icon = load_icon().context("loading tray icon")?;

    let show = MenuItem::with_id(MENU_SHOW, "Show RuststrataUI", true, None);
    let quit = MenuItem::with_id(MENU_QUIT, "Quit", true, None);
    let menu = Menu::with_items(&[&show, &quit])
        .map_err(|e| anyhow::anyhow!("building tray menu: {e}"))?;

    let icon_handle = TrayIconBuilder::new()
        .with_icon(icon)
        .with_tooltip("RuststrataUI")
        .with_menu(Box::new(menu))
        // Left click / double click restores the window; the menu is on the
        // right click (with Show / Quit).
        .with_menu_on_left_click(false)
        .with_menu_on_right_click(true)
        .build()
        .map_err(|e| anyhow::anyhow!("creating tray icon: {e}"))?;

    Ok(Tray {
        _icon: icon_handle,
    })
}

/// Decode `assets/rust.png` into the RGBA bytes `Icon::from_rgba` expects.
fn load_icon() -> Result<Icon> {
    const PNG_BYTES: &[u8] = include_bytes!("../assets/rust.png");

    let decoder = png::Decoder::new(std::io::Cursor::new(PNG_BYTES));
    let mut reader = decoder
        .read_info()
        .context("reading tray icon PNG header")?;
    let buffer_len = reader
        .output_buffer_size()
        .context("tray icon PNG is too large to decode")?;
    let mut buf = vec![0u8; buffer_len];
    let info = reader
        .next_frame(&mut buf)
        .context("decoding tray icon PNG frame")?;
    if info.color_type != png::ColorType::Rgba || info.bit_depth != png::BitDepth::Eight {
        anyhow::bail!(
            "tray icon must be 8-bit RGBA, got {:?}/{:?}",
            info.color_type,
            info.bit_depth
        );
    }

    let (width, height) = (info.width, info.height);
    buf.truncate(info.buffer_size());
    Icon::from_rgba(buf, width, height).map_err(|e| anyhow::anyhow!("invalid tray icon: {e}"))
}
