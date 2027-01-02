#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod cli_spec;
mod fonts;
mod instance;
mod runner;
mod settings;
mod sysstats;
mod telemetry;
mod theme;
mod tray;
mod window;

const APP_TITLE: &str = concat!("RuststrataUI ", env!("CARGO_PKG_VERSION"));

fn main() -> eframe::Result {
    // Hold the guard for the whole of `main`: dropping it releases the named
    // mutex. A second launch exits here before loading settings or starting
    // the GUI, and tries to bring the existing window forward.
    let Some(_instance) = instance::acquire(APP_TITLE) else {
        return Ok(());
    };
    // Load the settings once: the window opens at the last-used size, and the
    // same struct is moved into the app, which persists changes to it.
    let settings = settings::Settings::load();
    // Sanity filter: non-finite or absurdly small values in the file are
    // ignored in favour of the default (the window's own minimum is larger,
    // and winit clamps to it).
    let initial_size = settings
        .window_size
        .filter(|s| {
            s[0].is_finite() && s[1].is_finite() && s[0] >= 200.0 && s[1] >= 150.0
        })
        .unwrap_or([1280.0, 860.0]);

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(initial_size)
            .with_min_inner_size([940.0, 620.0])
            .with_title(APP_TITLE),
        // Window geometry is ours to manage (settings.json `window_size` +
        // `window_position`); keep eframe's own window persistence out of the
        // picture so the two can never fight over the geometry.
        persist_window: false,
        ..Default::default()
    };
    let saved_position = settings.window_position;
    eframe::run_native(
        "RuststrataUI",
        native_options,
        // Install the Impulse theme before the first frame. Applying it only
        // in `App::logic` raced the first pass: egui resolves the role styles
        // (`TextStyle::Name("heading")` on the top-bar wordmark) against the
        // style in effect during `App::ui`, and the first launch panicked with
        // only the pristine default text styles present. The first-frame apply
        // in `App::logic` stays as a safety net.
        Box::new(move |cc| {
            theme::apply(&cc.egui_ctx);
            // The root window is created hidden and only shown after the first
            // painted frame, so placing it here lands before it is visible.
            // Physical pixels are used directly on Windows/Linux; the saved
            // position is validated against the monitors actually connected
            // now (see `window.rs` for the multi-monitor rules).
            if let Some(win) = cc.winit_window() {
                window::restore_saved_position(
                    win,
                    saved_position,
                    settings.window_size,
                    cc.egui_ctx.zoom_factor(),
                );
            }
            Ok(Box::new(app::App::new(settings, &cc.egui_ctx)))
        }),
    )
}
