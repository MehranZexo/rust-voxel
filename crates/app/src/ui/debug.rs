pub fn debug_panel(
    ctx: &egui::Context,
    fps: f32,
    frames: u64,
    pos: glam::Vec3,
    on_ground: bool,
    audio: Option<&crate::engine::audio::AudioInfo>,
) {
    egui::Window::new("Debug")
        .default_pos([10.0, 10.0])
        .resizable(false)
        .collapsible(false)
        .show(ctx, |ui| {
            ui.label(format!("FPS: {:.1}", fps));
            ui.label(format!("Frames: {}", frames));
            ui.label(format!("Pos: ({:.1}, {:.1}, {:.1})", pos.x, pos.y, pos.z));
            ui.label(format!("OnGround: {}", on_ground));

            if let Some(audio) = audio {
                ui.separator();
                ui.label(format!("Audio host: {}", audio.host_name));
                ui.label(format!(
                    "Default input: {}",
                    audio.default_input.as_deref().unwrap_or("(none)")
                ));
                ui.label(format!(
                    "Default output: {}",
                    audio.default_output.as_deref().unwrap_or("(none)")
                ));
                ui.collapsing(format!("Inputs ({})", audio.input_devices.len()), |ui| {
                    for dev in &audio.input_devices {
                        ui.label(dev);
                    }
                });
                ui.collapsing(format!("Outputs ({})", audio.output_devices.len()), |ui| {
                    for dev in &audio.output_devices {
                        ui.label(dev);
                    }
                });
            }
        });
}
