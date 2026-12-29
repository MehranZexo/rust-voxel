use crate::ui::UiAction;

pub fn pause_menu(ctx: &egui::Context, render_distance: i32, vsync: bool, scale: f32) -> UiAction {
    let mut action = UiAction::None;
    let _ = (render_distance, vsync, scale);

    let cyan = egui::Color32::from_rgb(0, 255, 220);
    let blue = egui::Color32::from_rgb(0, 180, 255);
    let pink = egui::Color32::from_rgb(255, 60, 120);
    let gray = egui::Color32::from_rgb(120, 140, 170);

    let screen = ctx.screen_rect();
    egui::Area::new(egui::Id::new("pause_dim"))
        .fixed_pos(screen.min)
        .order(egui::Order::Background)
        .show(ctx, |ui| {
            ui.painter()
                .rect_filled(screen, 0.0, egui::Color32::from_black_alpha(150));
        });

    egui::Window::new("Pause")
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .title_bar(false)
        .frame(
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_unmultiplied(10, 14, 26, 240))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_unmultiplied(0, 255, 220, 90),
                ))
                .inner_margin(egui::Margin::same(20.0)),
        )
        .show(ctx, |ui| {
            ui.set_min_width(300.0);
            ui.vertical_centered(|ui| {
                ui.heading(egui::RichText::new("Paused").size(26.0).color(cyan));
                ui.add_space(14.0);

                if neon_button(ui, "▶  Resume", cyan, 240.0) {
                    action = UiAction::Resume;
                }
                ui.add_space(6.0);
                if neon_button(ui, "⚙  Settings", blue, 240.0) {
                    action = UiAction::OpenGameSettings;
                }

                ui.add_space(12.0);
                ui.separator();
                ui.label(egui::RichText::new("Multiplayer").color(blue));
                ui.add_space(4.0);
                if neon_button(ui, "Host game (UDP 28080)", blue, 240.0) {
                    action = UiAction::Host;
                }
                let id = egui::Id::new("join_address");
                let mut address = ctx.data_mut(|data| {
                    data.get_persisted::<String>(id)
                        .unwrap_or_else(|| "127.0.0.1:28080".to_owned())
                });
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut address).desired_width(164.0));
                    if neon_button(ui, "Join", blue, 62.0) {
                        action = UiAction::Join(address.clone());
                    }
                });
                ctx.data_mut(|data| data.insert_persisted(id, address));

                ui.add_space(12.0);
                ui.separator();
                ui.add_space(4.0);
                if neon_button(ui, "💾  Save & Main Menu", cyan, 240.0) {
                    action = UiAction::BackToMain;
                }
                ui.add_space(6.0);
                if neon_button(ui, "⏻  Exit to Desktop", pink, 240.0) {
                    action = UiAction::Exit;
                }

                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new("Press Esc to resume")
                        .small()
                        .color(gray),
                );
            });
        });

    action
}

fn neon_button(ui: &mut egui::Ui, label: &str, color: egui::Color32, width: f32) -> bool {
    let response = ui.add(
        egui::Button::new(
            egui::RichText::new(label)
                .size(15.0)
                .color(egui::Color32::WHITE),
        )
        .fill(egui::Color32::from_rgba_unmultiplied(16, 20, 34, 235))
        .stroke(egui::Stroke::new(1.4_f32, color))
        .min_size(egui::vec2(width, 34.0)),
    );
    let glow = ui.ctx().animate_bool(response.id, response.hovered());
    if glow > 0.01 {
        let painter = ui.ctx().layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("pause_glow"),
        ));
        painter.rect_stroke(
            response.rect.expand(2.0 + 3.0 * glow),
            6.0,
            egui::Stroke::new(
                2.0_f32,
                egui::Color32::from_rgba_unmultiplied(
                    color.r(),
                    color.g(),
                    color.b(),
                    (130.0 * glow) as u8,
                ),
            ),
        );
    }
    response.clicked()
}
