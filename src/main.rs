#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod data;
mod engine;
mod models;
mod theme;
mod ui;

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Victoria 3 META Companion (Patch 1.15.3)")
            .with_inner_size([1360.0_f32, 900.0_f32])
            .with_min_inner_size([960.0_f32, 640.0_f32]),
        ..Default::default()
    };

    eframe::run_native(
        "Victoria 3 META Companion (Patch 1.15.3)",
        native_options,
        Box::new(|cc| Ok(Box::new(ui::Vic3App::new(cc)))),
    )
}
