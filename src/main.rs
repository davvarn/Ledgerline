#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod exporter_excel;
mod exporter_pdf;
mod i18n;
mod importer;
mod models;
mod recurring;
mod storage;
mod ui_kit;
mod views_extra;

#[cfg(test)]
mod tests;

use eframe::egui;
use std::sync::Arc;

const APP_LOGO_PNG: &[u8] = include_bytes!("../assets/logo.png");

fn load_app_icon() -> Option<Arc<egui::IconData>> {
    let img = image::load_from_memory(APP_LOGO_PNG).ok()?.into_rgba8();
    let (width, height) = img.dimensions();
    Some(Arc::new(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    }))
}

fn main() -> eframe::Result<()> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(concat!("Ledgerline v", env!("CARGO_PKG_VERSION")))
        .with_inner_size([1240.0, 820.0])
        .with_min_inner_size([860.0, 600.0])
        .with_drag_and_drop(true);

    if let Some(icon) = load_app_icon() {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    let capture_dir = std::env::args()
        .skip_while(|a| a != "--capture-screenshots")
        .nth(1)
        .map(std::path::PathBuf::from);

    eframe::run_native(
        "Ledgerline",
        options,
        Box::new(move |cc| {
            app::configure_nordic_style(&cc.egui_ctx);
            let mut application = app::KlarBudgetApp::new();
            if let Some(dir) = capture_dir {
                application.enable_screenshot_capture(dir);
            }
            Ok(Box::new(application))
        }),
    )
}
