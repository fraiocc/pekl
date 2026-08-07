#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod deobfuscator;
mod gui;
mod theme;
mod widgets;
mod titlebar;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([700.0, 500.0])
            .with_min_inner_size([500.0, 400.0])
            .with_drag_and_drop(true)
            .with_decorations(false)
            .with_transparent(true),
        ..Default::default()
    };

    eframe::run_native(
        "Pekl Repacker",
        options,
        Box::new(|cc| Ok(Box::new(gui::PeklApp::new(cc)))),
    )
}
