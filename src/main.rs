#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod data;
mod engine;
mod models;
mod theme;
mod ui;

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Vic3 META Companion")
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([960.0, 640.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Vic3 META Companion",
        native_options,
        Box::new(|cc| Ok(Box::new(ui::Vic3App::new(cc)))),
    )
}
