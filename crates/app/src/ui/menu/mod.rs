pub mod main;
pub mod settings;
pub mod worlds;

use crate::ui::{HudState, MenuScreen, UiAction};

pub fn draw(
    ctx: &egui::Context,
    hud: &HudState<'_>,
    render_distance: i32,
    vsync: bool,
    scale: f32,
) -> UiAction {
    ctx.request_repaint();
    match hud.menu {
        MenuScreen::Main => {
            neon_background(ctx);
            main::screen(ctx)
        }
        MenuScreen::Worlds => {
            neon_background(ctx);
            worlds::screen(ctx, hud)
        }
        MenuScreen::Settings => {
            neon_background(ctx);
            settings::screen(ctx, hud, render_distance, vsync, scale)
        }
        MenuScreen::GameSettings => {
            dim_background(ctx);
            crate::ui::game_settings::screen(ctx, hud, render_distance, vsync, scale)
        }
        MenuScreen::Playing => UiAction::None,
    }
}

fn dim_background(ctx: &egui::Context) {
    let rect = ctx.screen_rect();
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Background,
        egui::Id::new("game_settings_dim"),
    ));
    painter.rect_filled(rect, 0.0, egui::Color32::from_black_alpha(165));
}

pub fn neon_background(ctx: &egui::Context) {
    let t = ctx.input(|i| i.time) as f32;
    let rect = ctx.screen_rect();
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Background,
        egui::Id::new("menu_bg"),
    ));
    painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(7, 9, 16));
    let pulse = 0.5 + 0.5 * (t * 1.6).sin();
    let grid = egui::Color32::from_rgba_unmultiplied(0, 255, 220, (16.0 + 26.0 * pulse) as u8);
    let stroke = egui::Stroke::new(1.0_f32, grid);
    let step = 48.0;
    let mut x = rect.left();
    while x < rect.right() {
        painter.line_segment(
            [egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())],
            stroke,
        );
        x += step;
    }
    let mut y = rect.top();
    while y < rect.bottom() {
        painter.line_segment(
            [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
            stroke,
        );
        y += step;
    }
    let cx = rect.center().x + (t * 0.6).sin() * rect.width() * 0.25;
    let cy = rect.center().y + (t * 0.9).cos() * rect.height() * 0.2;
    painter.circle_filled(
        egui::pos2(cx, cy),
        150.0,
        egui::Color32::from_rgba_unmultiplied(0, 180, 255, 26),
    );
    painter.circle_filled(
        egui::pos2(
            rect.right() - cx + rect.left(),
            rect.bottom() - cy + rect.top(),
        ),
        190.0,
        egui::Color32::from_rgba_unmultiplied(255, 0, 200, 20),
    );
}

pub fn neon_button(ui: &mut egui::Ui, label: &str, color: egui::Color32, width: f32) -> bool {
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
            egui::Id::new("menu_glow"),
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

pub fn panel(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::none()
        .fill(egui::Color32::from_rgba_unmultiplied(10, 14, 26, 240))
        .stroke(egui::Stroke::new(
            1.5_f32,
            egui::Color32::from_rgba_unmultiplied(0, 255, 220, 90),
        ))
        .inner_margin(egui::Margin::same(18.0))
        .show(ui, add);
}
