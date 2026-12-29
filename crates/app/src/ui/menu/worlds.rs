use super::{neon_button, panel};
use crate::ui::{HudState, UiAction};

pub fn screen(ctx: &egui::Context, hud: &HudState<'_>) -> UiAction {
    let mut action = UiAction::None;
    let cyan = egui::Color32::from_rgb(0, 255, 220);
    let blue = egui::Color32::from_rgb(0, 180, 255);
    let pink = egui::Color32::from_rgb(255, 60, 120);
    let gray = egui::Color32::from_rgb(120, 140, 170);
    let dim = egui::Color32::from_rgb(150, 165, 195);

    egui::Window::new("worlds")
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .title_bar(false)
        .frame(egui::Frame::none())
        .show(ctx, |ui| {
            panel(ui, |ui| {
                ui.set_min_width(440.0);
                ui.horizontal(|ui| {
                    ui.heading(egui::RichText::new("Worlds").size(24.0).color(cyan));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if neon_button(ui, "← Back", gray, 92.0) {
                            action = UiAction::BackToMain;
                        }
                    });
                });
                ui.add_space(10.0);
                egui::ScrollArea::vertical()
                    .max_height(220.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if hud.worlds.is_empty() {
                            ui.label(
                                egui::RichText::new("No worlds yet — create one below.").color(dim),
                            );
                        }
                        for w in hud.worlds {
                            let active = hud.active_world == Some(w.name.as_str());
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(format!("{}  ·  seed {}", w.name, w.seed))
                                        .color(if active { cyan } else { egui::Color32::WHITE }),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if neon_button(ui, "Delete", pink, 70.0) {
                                            action = UiAction::DeleteWorld(w.name.clone());
                                        }
                                        if neon_button(ui, "Play", cyan, 60.0) {
                                            action = UiAction::PlayWorld(w.name.clone());
                                        }
                                    },
                                );
                            });
                            ui.add_space(4.0);
                        }
                    });
                ui.add_space(12.0);
                ui.separator();
                ui.label(egui::RichText::new("Create new world").color(blue));
                let name_id = egui::Id::new("new_world_name");
                let seed_id = egui::Id::new("new_world_seed");
                let mut name = ctx.data_mut(|d| {
                    d.get_persisted::<String>(name_id)
                        .unwrap_or_else(|| "my-world".into())
                });
                let mut seed_text = ctx.data_mut(|d| {
                    d.get_persisted::<String>(seed_id)
                        .unwrap_or_else(|| "1337".into())
                });
                ui.horizontal(|ui| {
                    ui.label("Name");
                    ui.text_edit_singleline(&mut name);
                });
                ui.horizontal(|ui| {
                    ui.label("Seed");
                    ui.text_edit_singleline(&mut seed_text);
                });
                ctx.data_mut(|d| {
                    d.insert_persisted(name_id, name.clone());
                    d.insert_persisted(seed_id, seed_text.clone());
                });
                ui.add_space(6.0);
                if neon_button(ui, "＋ Create & Play", blue, 200.0) {
                    let seed = seed_text.trim().parse::<u32>().unwrap_or(1337);
                    action = UiAction::CreateWorld(name.trim().to_owned(), seed);
                }
            });
        });
    action
}
