use crate::app::App;
use crate::ui::{MenuScreen, UiAction};
use net::{Message as NetMessage, Session as NetworkSession};
use std::time::{SystemTime, UNIX_EPOCH};
use winit::event_loop::ActiveEventLoop;

impl App {
    pub(crate) fn apply_ui_action(&mut self, action: UiAction, event_loop: &ActiveEventLoop) {
        match action {
            UiAction::Exit => {
                tracing::info!("exit to desktop");
                self.prepare_for_exit();
                self.save_world();
                if let Some(renderer) = &self.renderer {
                    renderer.wait_idle();
                }
                event_loop.exit();
            }
            UiAction::Resume => {
                self.menu = MenuScreen::Playing;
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
                        self.menu = MenuScreen::Playing;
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
                            self.menu = MenuScreen::Playing;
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
                if self.menu == MenuScreen::Settings || self.menu == MenuScreen::Main {
                    self.apply_player_skin(&path);
                } else {
                    tracing::warn!("skin can only be changed from the main menu");
                }
            }
            UiAction::ToggleMonitor => {
                let new_state = !self.monitor.is_local_monitor();
                self.monitor.set_local_monitor(new_state);
                tracing::info!(
                    "local audio monitor: {}",
                    if new_state { "ON" } else { "OFF" }
                );
            }
            UiAction::ToggleMute => {
                let new_state = !self.monitor.is_muted();
                self.monitor.set_muted(new_state);
                tracing::info!("voice muted: {}", if new_state { "ON" } else { "OFF" });
            }
            UiAction::SetSensitivity(value) => {
                self.player.sensitivity = value.clamp(0.0005, 0.0080);
            }
            UiAction::ToggleThirdPerson => {
                self.third_person = !self.third_person;
            }

            UiAction::OpenWorlds => self.open_worlds(),
            UiAction::OpenSettings => self.open_settings(),
            UiAction::OpenGameSettings => {
                self.menu = MenuScreen::GameSettings;
                self.set_paused(true);
            }
            UiAction::CloseSettings => {
                if self.menu == MenuScreen::GameSettings {
                    self.menu = MenuScreen::Playing;
                    self.set_paused(true);
                } else {
                    self.back_to_main();
                }
            }
            UiAction::BackToMain => {
                if self.guest_world_backup.is_some() {
                    self.restore_guest_world(false);
                } else {
                    self.save_world();
                    self.session = None;
                }
                self.inventory_open = false;
                self.chat_open = false;
                self.set_paused(true);
                self.back_to_main();
                self.refresh_worlds();
            }
            UiAction::PlayWorld(name) => {
                if self.guest_world_backup.is_none() {
                    self.save_world();
                }
                self.play_world(&name);
            }
            UiAction::CreateWorld(name, seed) => {
                if self.guest_world_backup.is_none() {
                    self.save_world();
                }
                self.create_world(name, seed);
            }
            UiAction::DeleteWorld(name) => self.delete_world(&name),

            UiAction::SelectInputDevice(name) => {
                self.selected_input = name.clone();
                self.settings.input_device = name;
                let _ = self.settings.save(std::path::Path::new("settings.toml"));
                self.restart_audio();
            }
            UiAction::SelectOutputDevice(name) => {
                self.selected_output = name.clone();
                self.settings.output_device = name;
                let _ = self.settings.save(std::path::Path::new("settings.toml"));
                self.restart_audio();
            }
            UiAction::SwapEquipmentSlot(slot) => self.inventory.swap_equipment_slot(slot),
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
