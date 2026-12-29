use super::{neon_button, panel};
use crate::ui::UiAction;

pub fn screen(ctx: &egui::Context) -> UiAction {
    let mut action = UiAction::None;
    let t = ctx.input(|i| i.time) as f32;
    egui::Window::new("main_menu")
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .title_bar(false)
        .frame(egui::Frame::none())
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                let glow = 0.6 + 0.4 * (t * 2.0).sin();
                ui.label(egui::RichText::new("RUST VOXEL").size(44.0).strong().color(
                    egui::Color32::from_rgba_unmultiplied(0, 255, 220, (180.0 + 75.0 * glow) as u8),
                ));
                ui.label(
                    egui::RichText::new("neon voxel sandbox")
                        .size(13.0)
                        .color(egui::Color32::from_rgb(120, 140, 170)),
                );
                ui.add_space(22.0);
                panel(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        if neon_button(
                            ui,
                            "▶  Start / Worlds",
                            egui::Color32::from_rgb(0, 255, 200),
                            240.0,
                        ) {
                            action = UiAction::OpenWorlds;
                        }
                        ui.add_space(8.0);
                        if neon_button(
                            ui,
                            "⚙  Settings & Skin",
                            egui::Color32::from_rgb(0, 180, 255),
                            240.0,
                        ) {
                            action = UiAction::OpenSettings;
                        }
                        ui.add_space(8.0);
                        if neon_button(ui, "⏻  Exit", egui::Color32::from_rgb(255, 60, 120), 240.0)
                        {
                            action = UiAction::Exit;
                        }
                    });
                });
            });
        });
    action
}
