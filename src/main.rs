#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod cli_spec;
mod fonts;
mod runner;
mod settings;
mod sysstats;
mod telemetry;
mod theme;

fn main() -> eframe::Result {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 860.0])
            .with_min_inner_size([940.0, 620.0])
            .with_title(format!("RuststrataUI {}", env!("CARGO_PKG_VERSION"))),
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
        Box::new(|cc| {
            theme::apply(&cc.egui_ctx);
            Ok(Box::new(app::App::new()))
        }),
    )
}
