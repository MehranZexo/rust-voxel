pub mod menu;
pub mod settings;

pub fn debug_panel(ctx: &egui::Context, fps: f32, frames: u64) {
    egui::Window::new("Debug")
        .default_pos([10.0, 10.0])
        .resizable(false)
        .collapsible(false)
        .show(ctx, |ui| {
            ui.label(format!("FPS: {:.1}", fps));
            ui.label(format!("Frames: {}", frames));
        });
}
