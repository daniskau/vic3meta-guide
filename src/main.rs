#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod data;
mod engine;
mod models;
mod theme;
mod ui;

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("VIC3 // Netrunner META Companion (1.15.3)")
            .with_inner_size([1280.0_f32, 820.0_f32])
            .with_min_inner_size([960.0_f32, 640.0_f32]),
        ..Default::default()
    };

    eframe::run_native(
        "VIC3 // Netrunner META Companion (1.15.3)",
        native_options,
        Box::new(|cc| Ok(Box::new(ui::Vic3App::new(cc)))),
    )
}
