pub fn debug_panel(ctx: &egui::Context, fps: f32, frames: u64, pos: glam::Vec3, on_ground: bool) {
    egui::Window::new("Debug")
        .default_pos([10.0, 10.0])
        .resizable(false)
        .collapsible(false)
        .show(ctx, |ui| {
            ui.label(format!("FPS: {:.1}", fps));
            ui.label(format!("Frames: {}", frames));
            ui.label(format!("Pos: ({:.1}, {:.1}, {:.1})", pos.x, pos.y, pos.z));
            ui.label(format!("OnGround: {}", on_ground));
            ui.separator();
            ui.label("Audio controls: Pause menu (Esc)");
        });
}
