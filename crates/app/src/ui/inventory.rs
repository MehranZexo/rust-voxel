pub fn inventory_screen(
    ctx: &egui::Context,
    backpack: &[Option<&str>],
    hotbar: &[&str],
    selected_slot: usize,
    skin_preview: Option<egui::TextureId>,
) -> Option<super::UiAction> {
    let mut action = None;
    let screen = ctx.screen_rect();
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Background,
        egui::Id::new("inventory_dim"),
    ));
    painter.rect_filled(screen, 0.0, egui::Color32::from_black_alpha(150));

    egui::Window::new("Inventory")
        .id(egui::Id::new("minecraft_inventory"))
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .title_bar(false)
        .frame(
            egui::Frame::window(&ctx.style())
                .fill(egui::Color32::from_rgb(190, 190, 190))
                .stroke(egui::Stroke::new(
                    2.0_f32,
                    egui::Color32::from_rgb(70, 70, 70),
                ))
                .inner_margin(egui::Margin::same(14.0)),
        )
        .show(ctx, |ui| {
            ui.set_min_width(500.0);
            ui.horizontal(|ui| {
                ui.heading("Inventory");
                ui.add_space(250.0);
                if ui.button("Close  [E]").clicked() {
                    action = Some(super::UiAction::CloseInventory);
                }
            });
            ui.add_space(8.0);

            ui.horizontal(|ui| {
                egui::Frame::group(ui.style())
                    .fill(egui::Color32::from_rgb(150, 150, 150))
                    .show(ui, |ui| {
                        ui.set_min_size(egui::vec2(92.0, 138.0));
                        ui.vertical_centered(|ui| {
                            ui.add_space(22.0);
                            ui.label(
                                egui::RichText::new("◧")
                                    .size(62.0)
                                    .color(egui::Color32::from_rgb(65, 105, 135)),
                            );
                            if let Some(texture) = skin_preview {
                                ui.add(egui::Image::new((texture, egui::vec2(48.0, 96.0))));
                            }
                            ui.label("Player");
                        });
                    });
                ui.add_space(12.0);
                ui.vertical(|ui| {
                    ui.label("Items");
                    ui.add_space(4.0);
                    for row in 0..3 {
                        ui.horizontal(|ui| {
                            for col in 0..9 {
                                let index = row * 9 + col;
                                let item = backpack.get(index).copied().flatten();
                                if slot_button(ui, item, false) && item.is_some() {
                                    action = Some(super::UiAction::SwapInventorySlot(index));
                                }
                            }
                        });
                    }
                });
            });

            ui.add_space(12.0);
            ui.label("Hotbar");
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                for (index, item) in hotbar.iter().enumerate() {
                    if slot_button(ui, Some(item), index == selected_slot) {
                        action = Some(super::UiAction::SelectSlot(index));
                    }
                }
            });

            ui.add_space(14.0);
            ui.separator();
            ui.label("Character skin  ·  Minecraft 64×64 PNG");
            let id = egui::Id::new("player_skin_path");
            let mut path =
                ctx.data_mut(|data| data.get_persisted::<String>(id).unwrap_or_default());
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut path)
                        .hint_text("skins/my-skin.png")
                        .desired_width(350.0),
                );
                if ui.button("Apply skin").clicked() && !path.trim().is_empty() {
                    action = Some(super::UiAction::SetPlayerSkin(path.trim().to_owned()));
                }
            });
            ctx.data_mut(|data| data.insert_persisted(id, path));
            ui.label(
                egui::RichText::new(
                    "Put a 64×64 skin PNG in the project folder, then enter its path.",
                )
                .small(),
            );
        });
    action
}

fn slot_button(ui: &mut egui::Ui, item: Option<&str>, selected: bool) -> bool {
    let color = item
        .map(item_color)
        .unwrap_or(egui::Color32::from_rgb(105, 105, 105));
    let frame_color = if selected {
        egui::Color32::from_rgb(255, 232, 125)
    } else {
        egui::Color32::from_rgb(72, 72, 72)
    };
    let text = item
        .map(|name| name.chars().next().unwrap_or('?').to_string())
        .unwrap_or_default();
    let response = ui.add(
        egui::Button::new(
            egui::RichText::new(text)
                .size(18.0)
                .strong()
                .color(egui::Color32::WHITE),
        )
        .fill(color)
        .stroke(egui::Stroke::new(
            if selected { 2.0_f32 } else { 1.0_f32 },
            frame_color,
        ))
        .min_size(egui::vec2(42.0, 42.0)),
    );
    if let Some(name) = item {
        response.on_hover_text(name).clicked()
    } else {
        false
    }
}

fn item_color(name: &str) -> egui::Color32 {
    match name {
        "Grass" => egui::Color32::from_rgb(92, 145, 65),
        "Dirt" => egui::Color32::from_rgb(129, 86, 55),
        "Stone" => egui::Color32::from_rgb(125, 127, 130),
        "Sand" | "Sandstone" => egui::Color32::from_rgb(211, 191, 130),
        "Wood" => egui::Color32::from_rgb(147, 105, 62),
        "Leaf" => egui::Color32::from_rgb(69, 132, 68),
        "Water" => egui::Color32::from_rgb(66, 133, 200),
        "Snow" => egui::Color32::from_rgb(220, 232, 238),
        "Crystal" => egui::Color32::from_rgb(137, 101, 208),
        _ => egui::Color32::from_rgb(120, 120, 120),
    }
}
