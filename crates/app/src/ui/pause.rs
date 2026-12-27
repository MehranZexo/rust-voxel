use crate::ui::UiAction;

pub fn pause_menu(
    ctx: &egui::Context,
    main_menu: bool,
    render_distance: i32,
    vsync: bool,
    scale: f32,
) -> UiAction {
    let mut action = UiAction::None;
    let screen = ctx.screen_rect();
    egui::Area::new(egui::Id::new("pause_dim"))
        .fixed_pos(screen.min)
        .order(egui::Order::Background)
        .show(ctx, |ui| {
            ui.painter().rect_filled(
                screen,
                0.0,
                egui::Color32::from_rgba_premultiplied(0, 0, 0, 120),
            );
        });
    egui::Window::new("Pause")
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .resizable(false)
        .collapsible(false)
        .title_bar(false)
        .show(ctx, |ui| {
            ui.set_min_width(240.0);
            ui.vertical_centered(|ui| {
                ui.heading(if main_menu { "Rust Voxel" } else { "Paused" });
                if ui.button("Host game (UDP 28080)").clicked() {
                    action = UiAction::Host;
                }
                let id = egui::Id::new("join_address");
                let mut address = ctx.data_mut(|data| {
                    data.get_persisted::<String>(id)
                        .unwrap_or_else(|| "127.0.0.1:28080".to_owned())
                });
                ui.horizontal(|ui| {
                    ui.text_edit_singleline(&mut address);
                    if ui.button("Join").clicked() {
                        action = UiAction::Join(address.clone());
                    }
                });
                ctx.data_mut(|data| data.insert_persisted(id, address));
                ui.add_space(12.0);
                if ui
                    .add_sized(
                        [200.0, 32.0],
                        egui::Button::new(if main_menu { "Singleplayer" } else { "Resume" }),
                    )
                    .clicked()
                {
                    action = UiAction::Resume;
                }
                ui.add_space(8.0);
                ui.label("Graphics");
                ui.label(format!("Render distance: {render_distance} chunks"));
                ui.horizontal(|ui| {
                    if ui.button("Low").clicked() {
                        action = UiAction::SetPreset(0);
                    }
                    if ui.button("Medium").clicked() {
                        action = UiAction::SetPreset(1);
                    }
                    if ui.button("High").clicked() {
                        action = UiAction::SetPreset(2);
                    }
                });
                let mut distance = render_distance;
                if ui
                    .add(egui::Slider::new(&mut distance, 2..=12).text("chunks"))
                    .changed()
                {
                    action = UiAction::SetRenderDistance(distance);
                }
                let mut scale_value = scale;
                if ui
                    .add(egui::Slider::new(&mut scale_value, 0.5..=1.0).text("resolution scale"))
                    .changed()
                {
                    action = UiAction::SetResolutionScale(scale_value);
                }
                if ui
                    .button(format!("VSync: {}", if vsync { "On" } else { "Off" }))
                    .clicked()
                {
                    action = UiAction::ToggleVsync;
                }
                ui.add_space(6.0);
                if ui
                    .add_sized([200.0, 32.0], egui::Button::new("Exit to Desktop"))
                    .clicked()
                {
                    action = UiAction::Exit;
                }
                ui.add_space(6.0);
                ui.label("Press Esc to resume");
            });
        });
    action
}
