mod api;
mod app;
mod config;
mod state;
mod ui;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 780.0])
            .with_min_inner_size([900.0, 600.0])
            .with_title("Cloudboard — Unofficial Dashboard for Cloudflare"),
        ..Default::default()
    };

    eframe::run_native(
        "Cloudboard — Unofficial Dashboard for Cloudflare",
        native_options,
        Box::new(|cc| Ok(Box::new(app::CloudboardApp::new(cc)))),
    )
}
