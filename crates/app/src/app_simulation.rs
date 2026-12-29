use crate::app::App;
use crate::gameplay::player::PlayerInput;
use crate::world::block::Block;
use crate::world::raycast;
use net::Message as NetMessage;
use net::Session as NetworkSession;
use std::time::Instant;
use winit::keyboard::KeyCode;

impl App {
    pub(crate) fn update_simulation(&mut self) {
        if !self.paused {
            let now = Instant::now();
            let dt = now.duration_since(self.last_time).as_secs_f32().min(0.1);
            self.last_time = now;

            let smoothing = (dt * 12.0).clamp(0.0, 1.0);
            for remote in self.remote_players.values_mut() {
                remote.position = remote.position.lerp(remote.target, smoothing);
            }

            let input = PlayerInput {
                forward: (if self.keys.contains(&KeyCode::KeyW) {
                    1.0
                } else {
                    0.0
                }) - (if self.keys.contains(&KeyCode::KeyS) {
                    1.0
                } else {
                    0.0
                }),
                right: (if self.keys.contains(&KeyCode::KeyD) {
                    1.0
                } else {
                    0.0
                }) - (if self.keys.contains(&KeyCode::KeyA) {
                    1.0
                } else {
                    0.0
                }),
                jump: self.keys.contains(&KeyCode::Space),
                run: self.keys.contains(&KeyCode::ShiftLeft),
                crouch: self.keys.contains(&KeyCode::ControlLeft),
            };

            self.weather.update(self.player.eye_pos(), dt);

            if let Some(world) = &mut self.world {
                self.player.update(world, &input, dt);

                let moved = self.player.vel.length() * dt;
                self.survival
                    .tick(&mut self.player, dt, self.game_mode, moved, input.jump);

                self.entities
                    .update(world, self.player.pos, dt, self.settings.render_distance);

                if self.left_mouse_held && self.game_mode.can_break() {
                    let target =
                        raycast::raycast(world, self.player.eye_pos(), self.player.forward(), 6.0)
                            .map(|hit| hit.pos);
                    if target != self.breaking_target {
                        self.breaking_target = target;
                        self.break_time = 0.0;
                    }
                    if let Some(pos) = target {
                        self.break_time += dt;
                        let needed = crate::gameplay::items::effective_break_seconds(
                            world.get_block(pos.x, pos.y, pos.z),
                            &self.inventory,
                            self.game_mode,
                        );
                        if self.break_time >= needed {
                            let mut apply_local = true;
                            if let Some(session) = &mut self.session {
                                session.send(&NetMessage::BlockEdit {
                                    player_id: session.player_id(),
                                    position: [pos.x, pos.y, pos.z],
                                    block: Block::Air as u8,
                                });
                                apply_local = session.is_host();
                            }
                            if apply_local {
                                world.set_block(pos.x, pos.y, pos.z, Block::Air);
                            }
                            self.breaking_target = None;
                            self.break_time = 0.0;
                            self.left_mouse_held = false;
                        }
                    }
                }
            }

            if self.session.as_ref().is_some_and(NetworkSession::is_host) {
                self.entity_sync_timer += dt;
                if self.entity_sync_timer >= 0.1 {
                    self.entity_sync_timer %= 0.1;
                    let states = self.entities.network_snapshots();
                    if let Some(session) = &mut self.session {
                        for state in states {
                            session.send(&NetMessage::EntityState {
                                entity_id: state.id,
                                position: state.position.to_array(),
                                yaw: state.yaw,
                                state: state.state,
                            });
                        }
                    }
                }
            } else {
                self.entity_sync_timer = 0.0;
            }

            self.update_world_streaming();
            self.process_network();

            self.autosave_timer += dt;
            if self.autosave_timer >= self.settings.autosave_secs {
                self.autosave_timer = 0.0;
                self.save_world();
            }
        } else {
            self.last_time = Instant::now();
        }
    }

    pub(crate) fn enter_host_world(&mut self, seed: u32) {
        if self.guest_world_backup.is_none() {
            self.guest_world_backup = self.world.clone();
            self.guest_player_backup = Some(self.player.clone());
        }
        self.world = Some(crate::world::World::new(seed));
        self.streamer = Some(new_streamer(seed));
        self.entities = crate::gameplay::entities::EntitySystem::new();
        self.entities.set_network_client(true);
        self.weather.reset(seed);
        self.remote_players.clear();
        if let Some(renderer) = &mut self.renderer {
            renderer.upload_chunks(&[], &[]);
            renderer.upload_water(&[], &[]);
        }
    }

    pub(crate) fn restore_guest_world(&mut self, show_notice: bool) {
        self.session = None;
        self.connection_lost_notice = show_notice;
        if let Some(world) = self.guest_world_backup.take() {
            let seed = world.seed;
            let mut world = world;
            world.mark_all_dirty();
            self.world = Some(world);
            self.streamer = Some(new_streamer(seed));
            self.weather.reset(seed);
        }
        if let Some(player) = self.guest_player_backup.take() {
            self.player = player;
        }
        self.entities = crate::gameplay::entities::EntitySystem::new();
        self.remote_players.clear();
        if let Some(renderer) = &mut self.renderer {
            if let Some(world) = &self.world {
                crate::world::render_upload::upload_world_meshes(
                    world,
                    self.player.eye_pos(),
                    renderer,
                );
            }
        }
    }
}

fn new_streamer(seed: u32) -> crate::world::stream::ChunkStreamer {
    let workers = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4)
        .clamp(2, 8);
    crate::world::stream::ChunkStreamer::new(seed, workers)
}
