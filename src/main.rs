#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod engine;
mod gui;

use std::sync::mpsc;

fn load_window_icon() -> Option<eframe::egui::IconData> {
    let bytes = include_bytes!("../assets/icon.png");
    let img = image::load_from_memory(bytes).ok()?.into_rgba8();
    let (width, height) = img.dimensions();
    Some(eframe::egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

fn main() -> eframe::Result<()> {
    let (cmd_tx, cmd_rx) = mpsc::channel();
    let (event_tx, event_rx) = mpsc::channel();

    std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(engine::run_p2p_loop(cmd_rx, event_tx));
    });

    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_inner_size([640.0, 520.0])
        .with_min_inner_size([520.0, 440.0])
        .with_title("New Memo");

    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "New Memo",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(eframe::egui::Visuals::dark());
            Ok(Box::new(gui::NewMemoApp::new(cmd_tx, event_rx)))
        }),
    )
}