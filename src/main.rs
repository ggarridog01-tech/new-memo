#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod engine;
mod gui;

use std::sync::mpsc;

fn main() -> eframe::Result<()> {
    let (cmd_tx, cmd_rx) = mpsc::channel();
    let (event_tx, event_rx) = mpsc::channel();

    std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(engine::run_p2p_loop(cmd_rx, event_tx));
    });

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([640.0, 520.0])
            .with_min_inner_size([520.0, 440.0])
            .with_title("New Memo"),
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
