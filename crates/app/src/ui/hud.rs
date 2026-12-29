pub fn crosshair(ctx: &egui::Context) {
    let center = ctx.screen_rect().center();
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("crosshair"),
    ));
    let color = egui::Color32::from_rgba_unmultiplied(255, 255, 255, 200);
    let stroke = egui::Stroke::new(1.5_f32, color);
    let s = 6.0;
    painter.line_segment(
        [center - egui::vec2(s, 0.0), center + egui::vec2(s, 0.0)],
        stroke,
    );
    painter.line_segment(
        [center - egui::vec2(0.0, s), center + egui::vec2(0.0, s)],
        stroke,
    );
}

pub fn breaking_indicator(ctx: &egui::Context, progress: Option<f32>) {
    if let Some(progress) = progress {
        egui::Area::new(egui::Id::new("breaking_indicator"))
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 28.0])
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                ui.add(egui::ProgressBar::new(progress.clamp(0.0, 1.0)).desired_width(76.0));
            });
    }
}

pub fn chat_panel(ctx: &egui::Context, open: bool, messages: &[String]) -> Option<String> {
    let mut send = None;
    egui::Area::new(egui::Id::new("chat_history"))
        .anchor(egui::Align2::LEFT_BOTTOM, [18.0, -90.0])
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_unmultiplied(0, 0, 0, 105))
                .show(ui, |ui| {
                    for line in messages.iter().rev().take(6).rev() {
                        ui.label(egui::RichText::new(line).color(egui::Color32::WHITE));
                    }
                    if open {
                        let id = egui::Id::new("chat_input");
                        let mut input = ctx
                            .data_mut(|data| data.get_persisted::<String>(id).unwrap_or_default());
                        let response = ui.text_edit_singleline(&mut input);
                        response.request_focus();
                        if response.lost_focus()
                            && ui.input(|input| input.key_pressed(egui::Key::Enter))
                        {
                            let message = input.trim().to_owned();
                            if !message.is_empty() {
                                send = Some(message);
                            }
                            input.clear();
                        }
                        ctx.data_mut(|data| data.insert_persisted(id, input));
                    }
                });
        });
    send
}

pub fn connection_lost(ctx: &egui::Context, lost: bool) {
    if lost {
        egui::Window::new("Connection lost")
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label("The host stopped responding.");
            });
    }
}

pub fn player_list(ctx: &egui::Context, players: &[u32]) {
    if players.is_empty() {
        return;
    }
    egui::Window::new("Players")
        .anchor(egui::Align2::RIGHT_TOP, [-12.0, 12.0])
        .resizable(false)
        .collapsible(false)
        .show(ctx, |ui| {
            ui.label("You");
            for player in players {
                ui.label(format!("Player {player}"));
            }
        });
}

pub fn hotbar(ctx: &egui::Context, blocks: &[&str], selected_slot: usize) -> Option<usize> {
    let mut clicked = None;
    egui::Area::new(egui::Id::new("hotbar_label"))
        .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -30.0])
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_unmultiplied(0, 0, 0, 150))
                .inner_margin(egui::Margin::symmetric(12.0, 6.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for (index, block) in blocks.iter().enumerate() {
                            let button = egui::Button::new(format!("{}\n{}", index + 1, block))
                                .min_size(egui::vec2(64.0, 42.0));
                            let button = if index == selected_slot {
                                button.fill(egui::Color32::from_rgb(75, 110, 65))
                            } else {
                                button
                            };
                            if ui.add(button).clicked() {
                                clicked = Some(index);
                            }
                        }
                    });
                });
        });
    clicked
}

/// نوارهای سلامت / گرسنگی / حالت بازی — پایین-چپ صفحه.
pub fn survival_bars(ctx: &egui::Context, health: f32, hunger: f32, mode: &str) {
    egui::Area::new(egui::Id::new("survival_bars"))
        .anchor(egui::Align2::LEFT_BOTTOM, [18.0, -18.0])
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_unmultiplied(0, 0, 0, 120))
                .inner_margin(egui::Margin::symmetric(8.0, 5.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("♥").color(egui::Color32::from_rgb(255, 90, 90)),
                        );
                        ui.add(
                            egui::ProgressBar::new((health / 20.0).clamp(0.0, 1.0))
                                .desired_width(90.0)
                                .text(format!("{health:.0}")),
                        );
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new("🍗").color(egui::Color32::from_rgb(230, 170, 80)),
                        );
                        ui.add(
                            egui::ProgressBar::new((hunger / 20.0).clamp(0.0, 1.0))
                                .desired_width(90.0)
                                .text(format!("{hunger:.0}")),
                        );
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new(mode).color(egui::Color32::from_rgb(140, 220, 255)),
                        );
                    });
                });
        });
}
