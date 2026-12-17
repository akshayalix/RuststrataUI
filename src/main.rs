#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod cli_spec;
mod runner;
mod settings;
mod sysstats;
mod telemetry;

use app::TARGET_CLI_VERSION;

fn main() -> eframe::Result {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 860.0])
            .with_min_inner_size([940.0, 620.0])
            .with_title(format!(
                "RuststrataUI {} — target CLI rustingstrata {}",
                env!("CARGO_PKG_VERSION"),
                TARGET_CLI_VERSION
            )),
        ..Default::default()
    };
    eframe::run_native(
        "RuststrataUI",
        native_options,
        Box::new(|_cc| Ok(Box::new(app::App::new()))),
    )
}