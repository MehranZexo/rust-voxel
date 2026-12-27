use crate::app::App;
use crate::ui::UiAction;
use net::{Message as NetMessage, Session as NetworkSession};
use std::time::{SystemTime, UNIX_EPOCH};
use winit::event_loop::ActiveEventLoop;

impl App {
    pub(crate) fn apply_ui_action(&mut self, action: UiAction, event_loop: &ActiveEventLoop) {
        match action {
            UiAction::Exit => {
                tracing::info!("exit to desktop from pause menu");
                self.prepare_for_exit();
                self.save_world();
                if let Some(renderer) = &self.renderer {
                    renderer.wait_idle();
                }
                event_loop.exit();
            }
            UiAction::Resume => {
                self.main_menu = false;
                self.set_paused(false);
            }
            UiAction::SelectSlot(slot) => self.select_slot(slot),
            UiAction::CloseInventory => {
                self.inventory_open = false;
                self.set_paused(false);
            }
            UiAction::SwapInventorySlot(slot) => self.inventory.swap_backpack_slot(slot),
            UiAction::SetRenderDistance(distance) => {
                self.settings.render_distance = distance.clamp(2, 12);
                let _ = self.settings.save(std::path::Path::new("settings.toml"));
            }
            UiAction::ToggleVsync => {
                self.settings.vsync = !self.settings.vsync;
                if let Some(renderer) = &mut self.renderer {
                    renderer.set_vsync(self.settings.vsync);
                }
                let _ = self.settings.save(std::path::Path::new("settings.toml"));
            }
            UiAction::SetResolutionScale(scale) => {
                self.settings.resolution_scale = scale.clamp(0.5, 1.0);
                if let Some(renderer) = &mut self.renderer {
                    renderer.set_resolution_scale(self.settings.resolution_scale);
                }
                let _ = self.settings.save(std::path::Path::new("settings.toml"));
            }
            UiAction::SetPreset(preset) => {
                match preset {
                    0 => {
                        self.settings.render_distance = 3;
                        self.settings.resolution_scale = 0.65;
                        self.settings.vsync = false;
                    }
                    1 => {
                        self.settings.render_distance = 5;
                        self.settings.resolution_scale = 0.85;
                        self.settings.vsync = true;
                    }
                    _ => {
                        self.settings.render_distance = 8;
                        self.settings.resolution_scale = 1.0;
                        self.settings.vsync = true;
                    }
                }
                if let Some(renderer) = &mut self.renderer {
                    renderer.set_vsync(self.settings.vsync);
                    renderer.set_resolution_scale(self.settings.resolution_scale);
                }
                let _ = self.settings.save(std::path::Path::new("settings.toml"));
            }
            UiAction::Host => {
                self.connection_lost_notice = false;
                let seed = self.world.as_ref().map(|world| world.seed).unwrap_or(1337);
                match NetworkSession::host(28080, 1, seed) {
                    Ok(session) => {
                        self.session = Some(session);
                        self.main_menu = false;
                        self.set_paused(false);
                        tracing::info!("hosting UDP game on port 28080");
                    }
                    Err(err) => tracing::error!("could not host game: {err}"),
                }
            }
            UiAction::Join(address) => {
                self.connection_lost_notice = false;
                match address.parse::<std::net::SocketAddr>() {
                    Ok(address) => match NetworkSession::join(address, next_player_id()) {
                        Ok(session) => {
                            self.session = Some(session);
                            self.main_menu = false;
                            self.set_paused(false);
                            tracing::info!("joining {address}");
                        }
                        Err(err) => tracing::error!("could not join game: {err}"),
                    },
                    Err(err) => tracing::warn!("invalid server address: {err}"),
                }
            }
            UiAction::SendChat(text) => {
                self.chat_messages.push(format!("you: {text}"));
                if self.chat_messages.len() > 64 {
                    self.chat_messages.remove(0);
                }
                if let Some(session) = &mut self.session {
                    session.send(&NetMessage::Chat {
                        player_id: session.player_id(),
                        text,
                    });
                }
                self.chat_open = false;
            }
            UiAction::SetPlayerSkin(path) => {
                self.apply_player_skin(&path);
            }
            UiAction::None => {}
        }
    }
}

fn next_player_id() -> u32 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64;
    let mixed = nanos ^ (std::process::id() as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    ((mixed ^ (mixed >> 32)) as u32).max(2)
}
