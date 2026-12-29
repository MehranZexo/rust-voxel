use super::{block_name, App};
use crate::engine::audio::{spawn_opus_worker, AudioCapture, AudioInfo, AudioOutput};
use crate::engine::camera::Camera;
use crate::engine::renderer::Renderer;
use crate::ui::{HudState, MenuScreen, UiAction};
use crate::world::raycast;
use net::Session as NetworkSession;
use std::sync::Arc;
use std::time::Instant;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{DeviceEvent, ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.renderer.is_none() {
            let attrs = Window::default_attributes()
                .with_title("Rust Voxel")
                .with_inner_size(LogicalSize::new(1280.0, 720.0));
            let window = Arc::new(event_loop.create_window(attrs).expect("create window"));
            tracing::info!("window created");

            let renderer = pollster::block_on(Renderer::new(window));
            self.renderer = Some(renderer);
            if let Some(renderer) = &mut self.renderer {
                renderer.set_vsync(self.settings.vsync);
                renderer.set_resolution_scale(self.settings.resolution_scale);
            }
            if let Ok(path) = std::fs::read_to_string("player_skin.path") {
                self.apply_player_skin(path.trim());
            }

            // منوی اصلی قبل از لود جهان
            self.refresh_worlds();
            self.menu = MenuScreen::Main;
            self.paused = true;
            if let Some(r) = &self.renderer {
                r.set_paused(true);
            }

            if self.audio.is_none() {
                let info = AudioInfo::probe();
                tracing::info!(
                    "audio host: {} | inputs: {} | outputs: {}",
                    info.host_name,
                    info.input_devices.len(),
                    info.output_devices.len()
                );
                self.audio = Some(info);
            }
            if self.output.is_none() {
                let output = if self.selected_output.is_empty() {
                    None
                } else {
                    Some(self.selected_output.as_str())
                };
                match AudioOutput::start_with_device(output) {
                    Ok(out) => {
                        tracing::info!(
                            "audio output initialized: {} Hz, {} ch",
                            out.sample_rate,
                            out.channels
                        );
                        self.output = Some(out);
                    }
                    Err(err) => tracing::warn!("could not start audio output: {err}"),
                }
            }
            if self.capture.is_none() {
                let input = if self.selected_input.is_empty() {
                    None
                } else {
                    Some(self.selected_input.as_str())
                };
                let (tx, rx) = std::sync::mpsc::channel::<Vec<f32>>();
                match AudioCapture::start_with_device(input, tx) {
                    Ok(cap) => {
                        tracing::info!("audio capture initialized");
                        self.capture = Some(cap);
                        if let Some(out) = self.output.as_ref() {
                            let queue = out.queue_handle();
                            let join = spawn_opus_worker(
                                rx,
                                queue,
                                self.voice_inbox.clone(),
                                self.voice_outbox.clone(),
                                self.monitor.clone(),
                                self.voice_stats.clone(),
                                self.opus_worker_quit.clone(),
                            );
                            self.opus_worker_handle = Some(join);
                            tracing::info!("opus worker spawned (PTT=V, Mute=M)");
                        }
                    }
                    Err(err) => tracing::warn!("could not start audio capture: {err}"),
                }
            }

            self.last_time = Instant::now();
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        if matches!(event, WindowEvent::CloseRequested) {
            tracing::info!("close requested");
            self.prepare_for_exit();
            self.save_world();
            if let Some(r) = &self.renderer {
                r.wait_idle();
            }
            event_loop.exit();
            return;
        }

        match &event {
            WindowEvent::KeyboardInput { event: key_ev, .. } => {
                if let PhysicalKey::Code(code) = &key_ev.physical_key {
                    match key_ev.state {
                        ElementState::Pressed => {
                            if *code == KeyCode::F1 && !key_ev.repeat {
                                self.debug_visible = !self.debug_visible;
                                return;
                            }
                            if *code == KeyCode::Escape && !key_ev.repeat {
                                if self.inventory_open {
                                    self.inventory_open = false;
                                    self.set_paused(false);
                                } else if self.chat_open {
                                    self.chat_open = false;
                                } else if self.menu == MenuScreen::GameSettings {
                                    self.menu = MenuScreen::Playing;
                                    self.set_paused(true);
                                } else if self.menu == MenuScreen::Worlds
                                    || self.menu == MenuScreen::Settings
                                {
                                    self.menu = MenuScreen::Main;
                                } else if self.menu == MenuScreen::Main {
                                    // منوی اصلی: Esc کاری نمی‌کند
                                } else {
                                    self.set_paused(!self.paused);
                                }
                                return;
                            }
                            if *code == KeyCode::KeyV {
                                self.monitor.set_ptt(true);
                            }
                            if *code == KeyCode::KeyM && !key_ev.repeat {
                                let new_muted = !self.monitor.is_muted();
                                self.monitor.set_muted(new_muted);
                                tracing::info!(
                                    "voice muted: {}",
                                    if new_muted { "ON" } else { "OFF" }
                                );
                            }
                            if !self.paused {
                                if *code == KeyCode::KeyT {
                                    self.chat_open = true;
                                } else if *code == KeyCode::KeyE && !key_ev.repeat {
                                    self.inventory_open = true;
                                    self.set_paused(true);
                                    return;
                                } else if *code == KeyCode::F5 && !self.chat_open {
                                    self.third_person = !self.third_person;
                                }
                                if !self.chat_open {
                                    match code {
                                        KeyCode::Digit1 => self.select_slot(0),
                                        KeyCode::Digit2 => self.select_slot(1),
                                        KeyCode::Digit3 => self.select_slot(2),
                                        KeyCode::Digit4 => self.select_slot(3),
                                        KeyCode::Digit5 => self.select_slot(4),
                                        KeyCode::Digit6 => self.select_slot(5),
                                        KeyCode::Digit7 => self.select_slot(6),
                                        KeyCode::Digit8 => self.select_slot(7),
                                        KeyCode::Digit9 => self.select_slot(8),
                                        _ => {}
                                    }
                                }
                            }
                            if !self.chat_open {
                                self.keys.insert(*code);
                            }
                        }
                        ElementState::Released => {
                            if let PhysicalKey::Code(KeyCode::KeyV) = &key_ev.physical_key {
                                self.monitor.set_ptt(false);
                            }
                            self.keys.remove(code);
                        }
                    }
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                if *button == MouseButton::Left && *state == ElementState::Released {
                    self.left_mouse_held = false;
                    self.breaking_target = None;
                    self.break_time = 0.0;
                } else if *state == ElementState::Pressed {
                    self.handle_mouse_click(*button);
                }
            }
            WindowEvent::MouseWheel { delta, .. } if !self.paused && !self.chat_open => {
                let steps = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y.round() as i32,
                    MouseScrollDelta::PixelDelta(position) => (position.y / 32.0).round() as i32,
                };
                if steps != 0 {
                    self.inventory.cycle(steps);
                }
            }
            WindowEvent::Focused(false) => {
                if !self.paused {
                    self.set_paused(true);
                }
                self.keys.clear();
                self.monitor.set_ptt(false);
            }
            WindowEvent::Resized(size) => {
                if let Some(r) = &mut self.renderer {
                    r.resize(*size);
                }
            }
            WindowEvent::RedrawRequested => {
                self.update_simulation();

                let paused = self.paused;
                let player_ids: Vec<u32> = self.remote_players.keys().copied().collect();
                let backpack_names: Vec<Option<&str>> = self
                    .inventory
                    .backpack
                    .iter()
                    .map(|item| item.map(block_name))
                    .collect();
                let skin_preview = self.renderer.as_ref().and_then(|renderer| {
                    renderer.skin_preview.as_ref().map(|texture| texture.id())
                });
                let capture_snapshot = self.capture.as_ref().map(|c| c.snapshot());
                let voice_snapshot = {
                    let mut s = self.voice_stats.lock().unwrap().clone();
                    if let Ok(inbox) = self.voice_inbox.lock() {
                        s.remote_senders = inbox.buffers.len();
                        s.remote_frames_received = inbox.stats.remote_frames_received;
                    }
                    s
                };

                let breaking_progress = if self.left_mouse_held {
                    self.breaking_target.and_then(|pos| {
                        self.world.as_ref().map(|world| {
                            let needed = crate::gameplay::items::break_seconds(
                                world.get_block(pos.x, pos.y, pos.z),
                                None,
                                self.game_mode,
                            );
                            if needed.is_finite() && needed > 0.0 {
                                (self.break_time / needed).clamp(0.0, 1.0)
                            } else {
                                1.0
                            }
                        })
                    })
                } else {
                    None
                };

                let hud = HudState {
                    selected_block: block_name(self.inventory.selected_block()),
                    blocks: &[
                        block_name(self.inventory.slots[0]),
                        block_name(self.inventory.slots[1]),
                        block_name(self.inventory.slots[2]),
                        block_name(self.inventory.slots[3]),
                        block_name(self.inventory.slots[4]),
                        block_name(self.inventory.slots[5]),
                        block_name(self.inventory.slots[6]),
                        block_name(self.inventory.slots[7]),
                        block_name(self.inventory.slots[8]),
                    ],
                    selected_slot: self.inventory.selected,
                    inventory_open: self.inventory_open,
                    backpack: &backpack_names,
                    equipment: &self.inventory.equipment,
                    skin_preview,
                    on_ground: self.player.on_ground,
                    player_pos: self.player.pos,
                    breaking_progress,
                    chat_open: self.chat_open,
                    chat_messages: &self.chat_messages,
                    connection_lost: self.connection_lost_notice
                        || self
                            .session
                            .as_ref()
                            .is_some_and(NetworkSession::connection_lost),
                    player_ids: &player_ids,
                    menu: self.menu,
                    worlds: &self.world_entries,
                    active_world: self.active_world.as_deref(),
                    health: self.survival.stats.health,
                    hunger: self.survival.stats.hunger,
                    game_mode: self.game_mode.name(),
                    sensitivity: self.player.sensitivity,
                    third_person: self.third_person,
                    selected_input: &self.selected_input,
                    selected_output: &self.selected_output,
                    audio: self.audio.as_ref(),
                    capture: capture_snapshot.as_ref(),
                    voice_stats: Some(&voice_snapshot),
                    ptt_active: self.monitor.is_ptt(),
                    muted: self.monitor.is_muted(),
                    local_monitor: self.monitor.is_local_monitor(),
                    debug_visible: self.debug_visible,
                };

                let mut action = UiAction::None;
                let remote_positions: Vec<_> = self
                    .remote_players
                    .values()
                    .map(|player| (player.position, player.yaw))
                    .collect();
                let (entity_verts, entity_idxs) =
                    self.entities
                        .mesh(&self.player, self.third_person, &remote_positions);
                let (weather_verts, weather_idxs) = self.weather.mesh();
                let mut entity_verts = entity_verts;
                let mut entity_idxs = entity_idxs;
                let index_base = entity_verts.len() as u32;
                entity_verts.extend(weather_verts);
                entity_idxs.extend(weather_idxs.into_iter().map(|index| index + index_base));

                let target = self.world.as_ref().and_then(|world| {
                    raycast::raycast(world, self.player.eye_pos(), self.player.forward(), 6.0)
                        .map(|hit| hit.pos)
                });

                if let Some(r) = &mut self.renderer {
                    r.set_target_block(target);
                    let aspect = r.aspect();
                    let mut cam = Camera::new(aspect);
                    self.player.apply_to_camera(&mut cam);
                    if self.third_person {
                        cam.position = self.player.eye_pos() - self.player.forward() * 4.0
                            + glam::Vec3::Y * 1.2;
                    }
                    action = r.render(
                        &cam,
                        paused,
                        &hud,
                        self.settings.render_distance,
                        self.settings.vsync,
                        self.settings.resolution_scale,
                    );
                    r.upload_entities(&entity_verts, &entity_idxs);
                }

                self.apply_ui_action(action, event_loop);
            }
            _ => {}
        }

        if let Some(r) = &mut self.renderer {
            let _ = r.on_window_event(&event);
        }
    }

    fn device_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _device_id: winit::event::DeviceId,
        event: DeviceEvent,
    ) {
        if self.paused {
            return;
        }
        if let DeviceEvent::MouseMotion { delta } = event {
            self.player.mouse_look(delta.0, delta.1);
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(r) = &self.renderer {
            r.request_redraw();
        }
    }
}
