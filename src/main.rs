#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod fits;
mod image_loader;
mod models;
mod star_engine;
mod state;
mod ui;
mod video_exporter;

use app::AstroFlyApp;
use std::sync::Arc;

fn load_app_icon() -> Option<egui::IconData> {
    let bytes = include_bytes!("../assets/icon.png");
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

fn main() -> eframe::Result<()> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Astro Fly")
        .with_inner_size([1280.0, 800.0])
        .with_min_inner_size([1000.0, 700.0]);

    if let Some(icon) = load_app_icon() {
        viewport = viewport.with_icon(Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Astro Fly",
        options,
        Box::new(|cc| Ok(Box::new(AstroFlyApp::new(cc)))),
    )
}
