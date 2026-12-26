#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod cli_spec;
mod fonts;
mod runner;
mod settings;
mod sysstats;
mod telemetry;
mod theme;
mod tray;

fn main() -> eframe::Result {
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
            .with_title(format!("RuststrataUI {}", env!("CARGO_PKG_VERSION"))),
        // Window geometry is ours to manage (settings.json `window_size`);
        // keep eframe's own window persistence out of the picture so the two
        // can never fight over the size.
        persist_window: false,
        ..Default::default()
    };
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
            Ok(Box::new(app::App::new(settings, &cc.egui_ctx)))
        }),
    )
}
