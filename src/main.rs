#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod fonts;
mod state;
mod ui;

use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Teleprompter")
            .with_inner_size([960.0, 680.0])
            .with_min_inner_size([680.0, 460.0]),
        centered: true,
        persist_window: false,
        ..Default::default()
    };

    eframe::run_native(
        "Teleprompter",
        options,
        Box::new(|cc| Ok(Box::new(app::TeleprompterApp::new(cc)))),
    )
}
