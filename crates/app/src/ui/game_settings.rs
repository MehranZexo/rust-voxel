use crate::ui::menu::{neon_button, panel};
use crate::ui::{settings_sections as sec, HudState, UiAction};

pub fn screen(
    ctx: &egui::Context,
    hud: &HudState<'_>,
    render_distance: i32,
    vsync: bool,
    scale: f32,
) -> UiAction {
    let mut action = UiAction::None;
    let cyan = egui::Color32::from_rgb(0, 255, 220);
    let gray = egui::Color32::from_rgb(120, 140, 170);

    egui::Window::new("game_settings")
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .title_bar(false)
        .frame(egui::Frame::none())
        .show(ctx, |ui| {
            panel(ui, |ui| {
                ui.set_min_width(470.0);
                ui.horizontal(|ui| {
                    ui.heading(
                        egui::RichText::new("⚙  Game Settings")
                            .size(24.0)
                            .color(cyan),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if neon_button(ui, "← Back", gray, 92.0) {
                            action = UiAction::CloseSettings;
                        }
                    });
                });
                if let Some(world) = hud.active_world {
                    ui.label(
                        egui::RichText::new(format!("Playing: {world}"))
                            .small()
                            .color(gray),
                    );
                }
                ui.label(
                    egui::RichText::new("Skin can only be changed from the main menu.")
                        .small()
                        .color(egui::Color32::from_rgb(255, 170, 90)),
                );
                ui.add_space(8.0);
                egui::ScrollArea::vertical()
                    .max_height(420.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for next in [
                            sec::graphics(ui, render_distance, vsync, scale),
                            sec::controls(ui, hud),
                            sec::audio(ui, hud),
                            sec::devices(ctx, ui, hud),
                        ] {
                            if next != UiAction::None {
                                action = next;
                            }
                        }
                    });
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new("Esc / Back to pause menu")
                        .small()
                        .color(gray),
                );
            });
        });
    action
}
