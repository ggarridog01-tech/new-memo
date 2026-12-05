use crate::engine::{EngineCommand, EngineEvent};
use eframe::egui::{
    self, Align, Button, CentralPanel, Color32, Frame, Layout, Margin, ProgressBar, Rect,
    RichText, Rounding, Sense, Stroke, TopBottomPanel, Vec2,
};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender};

#[derive(PartialEq, Clone, Copy)]
enum Tab { Send, Receive, Transfers, About }

#[derive(PartialEq, Clone, Copy)]
enum ThemeMode { System, Light, Dark }

struct TransferItem {
    id: u64,
    title: String,
    downloaded_bytes: u64,
    total_bytes: u64,
    speed_mbps: f64,
    completed: bool,
}

pub struct NewMemoApp {
    cmd_tx: Sender<EngineCommand>,
    event_rx: Receiver<EngineEvent>,
    active_tab: Tab,
    theme: ThemeMode,
    selected_paths: Vec<PathBuf>,
    use_long_code: bool,
    active_code: Option<String>,
    receive_code_input: String,
    save_to_dir: String,
    transfers: Vec<TransferItem>,
    last_error: Option<String>,
}

impl NewMemoApp {
    pub fn new(cmd_tx: Sender<EngineCommand>, event_rx: Receiver<EngineEvent>) -> Self {
        let default_dir = std::env::var("USERPROFILE").map(|p| format!("{p}\\Downloads")).unwrap_or_else(|_| ".".into());
        Self {
            cmd_tx, event_rx,
            active_tab: Tab::Send,
            theme: ThemeMode::Dark,
            selected_paths: Vec::new(),
            use_long_code: false,
            active_code: None,
            receive_code_input: String::new(),
            save_to_dir: default_dir,
            transfers: Vec::new(),
            last_error: None,
        }
    }

    fn poll_engine_events(&mut self, ctx: &egui::Context) {
        while let Ok(event) = self.event_rx.try_recv() {
            match event {
                EngineEvent::Status(_) => {}
EngineEvent::ShareTicket(ticket) => {
self.active_code = Some(ticket);
}
EngineEvent::TransferProgress {
id,
title,
downloaded_bytes,
total_bytes,
speed_mbps,
completed,
} => {
if let Some(existing) = self.transfers.iter_mut().find(|t| t.id == id) {
existing.title = title;
existing.downloaded_bytes = downloaded_bytes;
existing.total_bytes = total_bytes;
existing.speed_mbps = speed_mbps;
existing.completed = completed;
} else {
self.transfers.push(TransferItem {
id,
title,
downloaded_bytes,
total_bytes,
speed_mbps,
completed,
});
}
}
EngineEvent::Error(err) => {
self.last_error = Some(err);
}
}
ctx.request_repaint();
}
}
}
impl eframe::App for NewMemoApp {
fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
self.poll_engine_events(ctx);
ctx.input(|i| {
for file in &i.raw.dropped_files {
if let Some(path) = &file.path {
if !self.selected_paths.contains(path) {
self.selected_paths.push(path.clone());
}
}
}
});
TopBottomPanel::top("top_nav")
.frame(Frame::none().fill(ctx.style().visuals.panel_fill).inner_margin(Margin::symmetric(20.0, 12.0)).stroke(Stroke::new(1.0_f32, Color32::from_gray(45))))
.show(ctx, |ui| {
ui.horizontal(|ui| {
ui.label(RichText::new("<->").size(18.0).strong().color(Color32::from_rgb(56, 152, 236)));
ui.add_space(16.0);
self.nav_tab(ui, "Send", Tab::Send);
ui.add_space(16.0);
self.nav_tab(ui, "Receive", Tab::Receive);
ui.add_space(16.0);
self.nav_tab(ui, "Transfers", Tab::Transfers);
ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
self.theme_selector(ui, ctx);
ui.add_space(16.0);
self.nav_tab(ui, "About", Tab::About);
});
});
});
CentralPanel::default()
.frame(Frame::none().fill(if self.theme == ThemeMode::Light { Color32::from_rgb(245, 246, 248) } else { Color32::from_rgb(24, 25, 28) }).inner_margin(Margin::symmetric(32.0, 24.0)))
.show(ctx, |ui| match self.active_tab {
Tab::Send => self.ui_send(ui),
Tab::Receive => self.ui_receive(ui),
Tab::Transfers => self.ui_transfers(ui),
Tab::About => self.ui_about(ui),
});
}
}
impl NewMemoApp {
fn nav_tab(&mut self, ui: &mut egui::Ui, label: &str, tab: Tab) {
let is_selected = self.active_tab == tab;
let text_color = if is_selected { ui.visuals().strong_text_color() } else { ui.visuals().text_color().gamma_multiply(0.65) };
let response = ui.add(Button::new(RichText::new(label).size(15.0).color(text_color)).frame(false));
if response.clicked() { self.active_tab = tab; }
if is_selected {
let rect = response.rect;
let underline = Rect::from_min_max(egui::pos2(rect.min.x, rect.max.y + 4.0), egui::pos2(rect.max.x, rect.max.y + 6.5));
ui.painter().rect_filled(underline, Rounding::same(2.0), Color32::from_rgb(45, 140, 240));
}
}
fn theme_selector(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
for (mode, label) in [(ThemeMode::Dark, "Dark"), (ThemeMode::Light, "Light"), (ThemeMode::System, "Auto")] {
let selected = self.theme == mode;
let btn = Button::new(RichText::new(label).size(12.0))
.fill(if selected { Color32::from_rgb(45, 140, 240) } else { Color32::TRANSPARENT })
.rounding(Rounding::same(4.0));
if ui.add(btn).clicked() {
self.theme = mode;
match mode {
ThemeMode::Light => ctx.set_visuals(egui::Visuals::light()),
ThemeMode::Dark | ThemeMode::System => ctx.set_visuals(egui::Visuals::dark()),
}
}
}
}
fn ui_send(&mut self, ui: &mut egui::Ui) {
ui.label(RichText::new("Send files").size(22.0));
ui.add_space(18.0);
if let Some(code) = &self.active_code.clone() {
Frame::none().fill(Color32::from_rgb(32, 34, 38)).stroke(Stroke::new(1.0_f32, Color32::from_gray(55))).rounding(Rounding::same(8.0)).inner_margin(Margin::same(20.0)).show(ui, |ui| {
ui.label(RichText::new("Share this ticket with the receiver:").weak());
ui.add_space(8.0);
ui.add(egui::TextEdit::multiline(&mut code.as_str()).desired_rows(3).desired_width(f32::INFINITY));
ui.add_space(12.0);
ui.horizontal(|ui| {
if ui.button("Copy code").clicked() { ui.ctx().copy_text(code.clone()); }
if ui.button("Stop sending").clicked() { self.active_code = None; self.selected_paths.clear(); }
});
});
return;
}
let drop_fill = if self.theme == ThemeMode::Light { Color32::from_rgb(235, 237, 240) } else { Color32::from_rgb(31, 33, 37) };
Frame::none().fill(drop_fill).stroke(Stroke::new(1.0_f32, Color32::from_gray(55))).rounding(Rounding::same(8.0)).inner_margin(Margin::symmetric(20.0, 28.0)).show(ui, |ui| {
ui.set_width(ui.available_width());
ui.vertical_centered(|ui| {
ui.label(RichText::new("Drop files or a folder here").size(16.0));
ui.add_space(10.0);
ui.label(RichText::new("or").size(13.0).weak());
ui.add_space(12.0);
ui.horizontal(|ui| {
let offset = (ui.available_width() - 290.0).max(0.0) / 2.0;
ui.add_space(offset);
let btn_fill = Color32::from_rgb(52, 54, 60);
if ui.add_sized([140.0, 34.0], Button::new(RichText::new("Choose files...").color(Color32::WHITE)).fill(btn_fill).rounding(Rounding::same(6.0))).clicked() {
if let Some(files) = rfd::FileDialog::new().pick_files() { self.selected_paths.extend(files); }
}
ui.add_space(8.0);
if ui.add_sized([140.0, 34.0], Button::new(RichText::new("Choose folder...").color(Color32::WHITE)).fill(btn_fill).rounding(Rounding::same(6.0))).clicked() {
if let Some(folder) = rfd::FileDialog::new().pick_folder() { self.selected_paths.push(folder); }
}
});
if !self.selected_paths.is_empty() {
ui.add_space(14.0);
ui.separator();
for path in &self.selected_paths {
let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
ui.label(RichText::new(format!("- {name}")).size(13.0));
}
}
});
});
ui.add_space(18.0);
ui.checkbox(&mut self.use_long_code, RichText::new("No Internet? Use a long code instead of four words").size(14.5));
ui.indent("offline_hint", |ui| {
ui.label(RichText::new("Works when both computers are on the same network. The long code has to be copied and pasted; it cannot be read out.").size(12.5).weak());
});
ui.add_space(22.0);
if self.gradient_button(ui, "Start sending", Vec2::new(165.0, 38.0)).clicked() && !self.selected_paths.is_empty() {
let _ = self.cmd_tx.send(EngineCommand::SendPaths { paths: self.selected_paths.clone() });
}
}
fn ui_receive(&mut self, ui: &mut egui::Ui) {
ui.label(RichText::new("Receive files").size(22.0));
ui.add_space(16.0);
ui.label("Paste the transfer ticket:");
ui.add_space(6.0);
ui.add_sized([ui.available_width(), 34.0], egui::TextEdit::singleline(&mut self.receive_code_input));
ui.add_space(14.0);
ui.label("Save to:");
ui.add_space(6.0);
ui.horizontal(|ui| {
ui.add_sized([ui.available_width() - 110.0, 32.0], egui::TextEdit::singleline(&mut self.save_to_dir));
if ui.add_sized([100.0, 32.0], Button::new("Browse...")).clicked() {
if let Some(dir) = rfd::FileDialog::new().pick_folder() { self.save_to_dir = dir.display().to_string(); }
}
});
ui.add_space(20.0);
if self.gradient_button(ui, "Start receiving", Vec2::new(165.0, 38.0)).clicked() && !self.receive_code_input.is_empty() {
self.last_error = None;
let _ = self.cmd_tx.send(EngineCommand::ReceiveTicket {
ticket: self.receive_code_input.trim().to_string(),
out_dir: PathBuf::from(&self.save_to_dir),
});
self.active_tab = Tab::Transfers;
}
}
fn ui_transfers(&mut self, ui: &mut egui::Ui) {
ui.label(RichText::new("Transfers").size(22.0));
ui.add_space(16.0);
if let Some(err) = &self.last_error {
ui.colored_label(Color32::from_rgb(240, 90, 90), err);
ui.add_space(12.0);
}
if self.transfers.is_empty() {
ui.label(RichText::new("No active transfers right now.").weak());
return;
}
let card_fill = if self.theme == ThemeMode::Light { Color32::from_rgb(235, 237, 240) } else { Color32::from_rgb(31, 33, 37) };
for item in self.transfers.iter().rev() {
let progress = if item.completed {
1.0_f32
} else if item.total_bytes > 0 {
(item.downloaded_bytes as f32 / item.total_bytes as f32).clamp(0.0, 1.0)
} else {
0.0_f32
};
let downloaded_mb = item.downloaded_bytes as f64 / 1_048_576.0;
let total_mb = item.total_bytes as f64 / 1_048_576.0;
Frame::none()
.fill(card_fill)
.stroke(Stroke::new(1.0_f32, Color32::from_gray(55)))
.rounding(Rounding::same(8.0))
.inner_margin(Margin::same(16.0))
.show(ui, |ui| {
ui.horizontal(|ui| {
ui.label(RichText::new(&item.title).size(15.0).strong());
ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
let badge_color = if item.completed {
Color32::from_rgb(65, 190, 130)
} else {
Color32::from_rgb(56, 152, 236)
};
ui.label(RichText::new(format!("{:.1} MB/s", item.speed_mbps)).size(13.5).strong().color(badge_color));
});
});
ui.add_space(10.0);
let bar_color = if item.completed {
Color32::from_rgb(45, 165, 135)
} else {
Color32::from_rgb(45, 140, 240)
};
ui.add(
ProgressBar::new(progress)
.fill(bar_color)
.show_percentage()
.animate(!item.completed),
);
ui.add_space(6.0);
ui.horizontal(|ui| {
ui.label(RichText::new(format!("{:.2} MB / {:.2} MB", downloaded_mb, total_mb)).size(12.5).weak());
});
});
ui.add_space(12.0);
}
}
fn ui_about(&mut self, ui: &mut egui::Ui) {
ui.label(RichText::new("About New Memo").size(22.0));
ui.add_space(12.0);
ui.label("Direct, end-to-end encrypted, verified and resumable file transfers.");
ui.add_space(8.0);
ui.label(RichText::new("Built with Rust, iroh (QUIC + TLS 1.3), BLAKE3, and egui.").weak());
}
fn gradient_button(&self, ui: &mut egui::Ui, text: &str, size: Vec2) -> egui::Response {
let (rect, response) = ui.allocate_exact_size(size, Sense::click());
if ui.is_rect_visible(rect) {
let painter = ui.painter();
let steps = 24;
let left_color = if response.hovered() { Color32::from_rgb(45, 125, 210) } else { Color32::from_rgb(35, 105, 185) };
let right_color = if response.hovered() { Color32::from_rgb(45, 155, 165) } else { Color32::from_rgb(35, 130, 140) };
let step_w = rect.width() / steps as f32;
for i in 0..steps {
let t = i as f32 / (steps - 1) as f32;
let color = Color32::from_rgb(
(left_color.r() as f32 * (1.0 - t) + right_color.r() as f32 * t) as u8,
(left_color.g() as f32 * (1.0 - t) + right_color.g() as f32 * t) as u8,
(left_color.b() as f32 * (1.0 - t) + right_color.b() as f32 * t) as u8,
);
let slice = Rect::from_min_max(egui::pos2(rect.min.x + i as f32 * step_w, rect.min.y), egui::pos2(rect.min.x + (i + 1) as f32 * step_w + 0.5, rect.max.y));
painter.rect_filled(slice, Rounding::ZERO, color);
}
painter.rect_stroke(rect, Rounding::same(6.0), Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 30)));
painter.text(rect.center(), egui::Align2::CENTER_CENTER, text, egui::FontId::proportional(15.0), Color32::from_rgb(225, 240, 250));
}
response
}
}