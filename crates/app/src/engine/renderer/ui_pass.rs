use super::Renderer;
use crate::ui::{HudState, MenuScreen, UiAction};

impl Renderer {
    pub(super) fn render_ui(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        paused: bool,
        hud: &HudState<'_>,
        render_distance: i32,
        vsync: bool,
        resolution_scale: f32,
    ) -> (UiAction, Vec<wgpu::CommandBuffer>) {
        let raw_input = self.egui_state.take_egui_input(&self.window);
        let action_cell = std::cell::RefCell::new(UiAction::None);
        let full_output = self.egui_ctx.run(raw_input, |ctx| {
            if hud.debug_visible {
                crate::ui::debug::debug_panel(
                    ctx,
                    self.fps_ema,
                    self.frame_count,
                    hud.player_pos,
                    hud.on_ground,
                );
            }

            if hud.menu != MenuScreen::Playing {
                let menu_action =
                    crate::ui::menu::draw(ctx, hud, render_distance, vsync, resolution_scale);
                if menu_action != UiAction::None {
                    *action_cell.borrow_mut() = menu_action;
                }
            } else if hud.inventory_open {
                if let Some(action) = crate::ui::inventory::inventory_screen(
                    ctx,
                    hud.backpack,
                    hud.blocks,
                    hud.selected_slot,
                    hud.equipment,
                    hud.skin_preview,
                ) {
                    *action_cell.borrow_mut() = action;
                }
            } else if !paused {
                crate::ui::hud::crosshair(ctx);
                crate::ui::hud::breaking_indicator(ctx, hud.breaking_progress);
                crate::ui::hud::connection_lost(ctx, hud.connection_lost);
                crate::ui::hud::player_list(ctx, hud.player_ids);
                crate::ui::hud::survival_bars(ctx, hud.health, hud.hunger, hud.game_mode);
                if let Some(message) =
                    crate::ui::hud::chat_panel(ctx, hud.chat_open, hud.chat_messages)
                {
                    *action_cell.borrow_mut() = UiAction::SendChat(message);
                }
                if let Some(slot) = crate::ui::hud::hotbar(ctx, hud.blocks, hud.selected_slot) {
                    *action_cell.borrow_mut() = UiAction::SelectSlot(slot);
                }
            } else {
                let pause_action =
                    crate::ui::pause::pause_menu(ctx, render_distance, vsync, resolution_scale);
                if pause_action != UiAction::None {
                    *action_cell.borrow_mut() = pause_action;
                }
            }
        });

        let action = action_cell.into_inner();
        self.egui_state
            .handle_platform_output(&self.window, full_output.platform_output);

        let pixels_per_point = full_output.pixels_per_point;
        let primitives = self
            .egui_ctx
            .tessellate(full_output.shapes, pixels_per_point);

        for (id, delta) in &full_output.textures_delta.set {
            self.egui_renderer
                .update_texture(&self.device, &self.queue, *id, delta);
        }

        let screen = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [self.config.width, self.config.height],
            pixels_per_point,
        };

        let command_buffers = self.egui_renderer.update_buffers(
            &self.device,
            &self.queue,
            encoder,
            &primitives,
            &screen,
        );

        {
            let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("egui"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            let mut pass = pass.forget_lifetime();
            self.egui_renderer.render(&mut pass, &primitives, &screen);
        }

        for id in &full_output.textures_delta.free {
            self.egui_renderer.free_texture(id);
        }

        (action, command_buffers)
    }
}
