use crate::gameplay::inventory::{Equipment, EquipmentSlot};
use crate::world::block::Block;

const ROW_GAP: f32 = 4.0;
const COL_GAP: f32 = 6.0;

pub fn inventory_screen(
    ctx: &egui::Context,
    backpack: &[Option<&str>],
    hotbar: &[&str],
    selected_slot: usize,
    equipment: &Equipment,
    skin_preview: Option<egui::TextureId>,
) -> Option<super::UiAction> {
    let mut action = None;

    let cyan = egui::Color32::from_rgb(0, 255, 220);
    let dim = egui::Color32::from_rgb(150, 165, 195);
    let panel_fill = egui::Color32::from_rgb(10, 15, 25);
    let group_fill = egui::Color32::from_rgb(15, 20, 35);
    let group_stroke = egui::Color32::from_rgb(0, 200, 200);

    let screen = ctx.screen_rect();
    ctx.layer_painter(egui::LayerId::new(
        egui::Order::Background,
        egui::Id::new("inventory_dim"),
    ))
    .rect_filled(screen, 0.0, egui::Color32::from_black_alpha(170));

    let panel_w = (screen.width() - 60.0).clamp(360.0, 820.0);
    let panel_h = (screen.height() - 40.0).clamp(260.0, 640.0);

    let eq_slot = (panel_w * 0.09).clamp(40.0, 60.0);
    let row_w = eq_slot * 3.0 + COL_GAP * 2.0;
    let inv_slot = ((panel_w - 60.0) / 9.0).clamp(26.0, 46.0);
    let hot_slot = (inv_slot + 4.0).clamp(30.0, 50.0);

    egui::Window::new("Inventory")
        .id(egui::Id::new("neon_inventory"))
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .title_bar(false)
        .fixed_size(egui::vec2(panel_w, panel_h))
        .frame(
            egui::Frame::none()
                .fill(panel_fill)
                .stroke(egui::Stroke::new(2.0_f32, cyan))
                .inner_margin(egui::Margin::same(12.0)),
        )
        .show(ctx, |ui| {
            // ── سربرگ ──
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("INVENTORY")
                        .size(20.0)
                        .strong()
                        .color(cyan),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .button(
                            egui::RichText::new("X  Close [E]")
                                .color(egui::Color32::from_rgb(255, 110, 110)),
                        )
                        .clicked()
                    {
                        action = Some(super::UiAction::CloseInventory);
                    }
                });
            });
            ui.add_space(4.0);
            ui.separator();
            ui.add_space(4.0);

            egui::ScrollArea::vertical()
                .max_height(ui.available_height())
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    // ── تجهیزات + بازیکن ──
                    ui.horizontal_top(|ui| {
                        // ستون تجهیزات: عرض ثابت، ردیف‌های فشرده و وسط‌چین
                        ui.vertical(|ui| {
                            ui.set_width(row_w + 20.0);
                            ui.label(egui::RichText::new("EQUIPMENT").color(cyan));
                            ui.add_space(2.0);
                            egui::Frame::group(ui.style())
                                .fill(group_fill)
                                .stroke(egui::Stroke::new(1.0_f32, group_stroke))
                                .inner_margin(egui::Margin::same(8.0))
                                .show(ui, |ui| {
                                    ui.set_width(row_w);
                                    // هلمت: وسط، بالای آرمور
                                    ui.horizontal(|ui| {
                                        ui.add_space(eq_slot + COL_GAP);
                                        if equip_slot(ui, equipment.helmet, "H", "Helmet", eq_slot)
                                            .clicked()
                                        {
                                            action = Some(super::UiAction::SwapEquipmentSlot(
                                                EquipmentSlot::Helmet,
                                            ));
                                        }
                                    });
                                    ui.add_space(ROW_GAP);
                                    // ردیف وسط: دست چپ / آرمور / دست راست
                                    ui.horizontal(|ui| {
                                        if equip_slot(
                                            ui,
                                            equipment.left_hand,
                                            "LH",
                                            "L-Hand",
                                            eq_slot,
                                        )
                                        .clicked()
                                        {
                                            action = Some(super::UiAction::SwapEquipmentSlot(
                                                EquipmentSlot::LeftHand,
                                            ));
                                        }
                                        ui.add_space(COL_GAP);
                                        if equip_slot(ui, equipment.armor, "A", "Armor", eq_slot)
                                            .clicked()
                                        {
                                            action = Some(super::UiAction::SwapEquipmentSlot(
                                                EquipmentSlot::Armor,
                                            ));
                                        }
                                        ui.add_space(COL_GAP);
                                        if equip_slot(
                                            ui,
                                            equipment.right_hand,
                                            "RH",
                                            "R-Hand",
                                            eq_slot,
                                        )
                                        .clicked()
                                        {
                                            action = Some(super::UiAction::SwapEquipmentSlot(
                                                EquipmentSlot::RightHand,
                                            ));
                                        }
                                    });
                                    ui.add_space(ROW_GAP);
                                    // لگینگ: وسط، زیر آرمور
                                    ui.horizontal(|ui| {
                                        ui.add_space(eq_slot + COL_GAP);
                                        if equip_slot(
                                            ui,
                                            equipment.leggings,
                                            "L",
                                            "Leggings",
                                            eq_slot,
                                        )
                                        .clicked()
                                        {
                                            action = Some(super::UiAction::SwapEquipmentSlot(
                                                EquipmentSlot::Leggings,
                                            ));
                                        }
                                    });
                                });
                        });

                        ui.add_space(12.0);

                        // ستون بازیکن
                        ui.vertical(|ui| {
                            ui.set_width((panel_w - row_w - 80.0).max(140.0));
                            ui.label(egui::RichText::new("PLAYER").color(cyan));
                            ui.add_space(2.0);
                            egui::Frame::group(ui.style())
                                .fill(group_fill)
                                .stroke(egui::Stroke::new(1.0_f32, group_stroke))
                                .inner_margin(egui::Margin::same(8.0))
                                .show(ui, |ui| {
                                    ui.vertical_centered(|ui| {
                                        ui.add_space(4.0);
                                        if let Some(tex) = skin_preview {
                                            ui.add(egui::Image::new((
                                                tex,
                                                egui::vec2(56.0, 112.0),
                                            )));
                                        } else {
                                            ui.add_space(24.0);
                                            ui.label(egui::RichText::new("(no skin)").color(dim));
                                            ui.add_space(24.0);
                                        }
                                        ui.add_space(4.0);
                                        ui.label(
                                            egui::RichText::new(worn_summary(equipment))
                                                .small()
                                                .color(dim),
                                        );
                                        ui.add_space(4.0);
                                    });
                                });
                        });
                    });

                    ui.add_space(6.0);
                    ui.separator();
                    ui.add_space(4.0);

                    // ── کوله‌پشتی ──
                    ui.label(egui::RichText::new("BACKPACK").color(cyan));
                    ui.add_space(2.0);
                    egui::Frame::group(ui.style())
                        .fill(group_fill)
                        .stroke(egui::Stroke::new(1.0_f32, group_stroke))
                        .show(ui, |ui| {
                            egui::ScrollArea::vertical()
                                .max_height((inv_slot * 3.0 + 24.0).min(ui.available_height()))
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    for row in 0..3 {
                                        ui.horizontal(|ui| {
                                            for col in 0..9 {
                                                let index = row * 9 + col;
                                                let item = backpack.get(index).copied().flatten();
                                                let resp = item_slot(ui, item, false, inv_slot);
                                                if resp.clicked() && item.is_some() {
                                                    action = Some(
                                                        super::UiAction::SwapInventorySlot(index),
                                                    );
                                                }
                                                ui.add_space(3.0);
                                            }
                                        });
                                        ui.add_space(3.0);
                                    }
                                });
                        });

                    ui.add_space(6.0);
                    ui.separator();
                    ui.add_space(4.0);

                    // ── هات‌بار ──
                    ui.label(egui::RichText::new("HOTBAR").color(cyan));
                    ui.add_space(2.0);
                    ui.horizontal_centered(|ui| {
                        for (index, item) in hotbar.iter().enumerate() {
                            let resp = item_slot(ui, Some(item), index == selected_slot, hot_slot);
                            if resp.clicked() {
                                action = Some(super::UiAction::SelectSlot(index));
                            }
                            ui.add_space(3.0);
                        }
                    });
                });
        });

    action
}

fn equip_slot(
    ui: &mut egui::Ui,
    item: Option<Block>,
    code: &str,
    label: &str,
    size: f32,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::click());
    let fill = if item.is_some() {
        egui::Color32::from_rgb(40, 50, 80)
    } else {
        egui::Color32::from_rgb(20, 30, 50)
    };
    let stroke = if resp.hovered() {
        egui::Color32::from_rgb(255, 255, 0)
    } else {
        egui::Color32::from_rgb(0, 200, 200)
    };
    ui.painter().rect_filled(rect, 5.0, fill);
    ui.painter()
        .rect_stroke(rect, 5.0, egui::Stroke::new(1.5_f32, stroke));

    let (top, top_color) = match item {
        Some(b) => (
            block_label(b).chars().next().unwrap_or('?').to_string(),
            item_color(block_label(b)),
        ),
        None => (code.to_string(), egui::Color32::from_rgb(90, 110, 140)),
    };
    ui.painter().text(
        rect.center() - egui::vec2(0.0, size * 0.12),
        egui::Align2::CENTER_CENTER,
        top,
        egui::FontId::proportional(size * 0.32),
        top_color,
    );
    ui.painter().text(
        rect.center() + egui::vec2(0.0, size * 0.24),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional((size * 0.18).max(9.0)),
        egui::Color32::from_rgb(120, 140, 170),
    );

    match item {
        Some(b) => resp.on_hover_text(block_label(b)),
        None => resp.on_hover_text(format!("Empty {label} slot")),
    }
}

fn item_slot(ui: &mut egui::Ui, item: Option<&str>, selected: bool, size: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::click());
    let fill = if item.is_some() {
        egui::Color32::from_rgb(40, 50, 80)
    } else {
        egui::Color32::from_rgb(20, 30, 50)
    };
    let stroke = if selected {
        egui::Color32::from_rgb(255, 255, 0)
    } else if resp.hovered() {
        egui::Color32::from_rgb(0, 255, 255)
    } else {
        egui::Color32::from_rgb(0, 150, 150)
    };
    let width = if selected { 2.5_f32 } else { 1.2_f32 };
    ui.painter().rect_filled(rect, 4.0, fill);
    ui.painter()
        .rect_stroke(rect, 4.0, egui::Stroke::new(width, stroke));

    if let Some(name) = item {
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            name.chars().next().unwrap_or('?').to_string(),
            egui::FontId::proportional(size * 0.45),
            item_color(name),
        );
        resp.on_hover_text(name)
    } else {
        resp
    }
}

fn worn_summary(eq: &Equipment) -> String {
    let mut parts: Vec<&str> = Vec::new();
    if let Some(b) = eq.helmet {
        parts.push(block_label(b));
    }
    if let Some(b) = eq.armor {
        parts.push(block_label(b));
    }
    if let Some(b) = eq.leggings {
        parts.push(block_label(b));
    }
    if let Some(b) = eq.left_hand {
        parts.push(block_label(b));
    }
    if let Some(b) = eq.right_hand {
        parts.push(block_label(b));
    }
    if parts.is_empty() {
        "Nothing worn".to_owned()
    } else {
        parts.join(" · ")
    }
}

fn block_label(b: Block) -> &'static str {
    match b {
        Block::Air => "Air",
        Block::Grass => "Grass",
        Block::Dirt => "Dirt",
        Block::Stone => "Stone",
        Block::Sand => "Sand",
        Block::Wood => "Wood",
        Block::Leaf => "Leaf",
        Block::Water => "Water",
        Block::Snow => "Snow",
        Block::Sandstone => "Sandstone",
        Block::Crystal => "Crystal",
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
