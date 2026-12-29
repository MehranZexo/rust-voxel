use super::{App, RemotePlayer};
use crate::gameplay::entities::EntitySnapshot;
use crate::world::block::Block;
use net::{Message as NetMessage, Session as NetworkSession};

impl App {
    pub(crate) fn process_network(&mut self) {
        let local_player = self
            .session
            .as_ref()
            .map(|session| (session.player_id(), session.is_host()));
        let messages = self
            .session
            .as_mut()
            .map(|session| {
                session.tick(
                    [self.player.pos.x, self.player.pos.y, self.player.pos.z],
                    self.player.yaw,
                    self.player.pitch,
                )
            })
            .unwrap_or_default();

        // 1) ارسال فریم‌های voice تولیدشده در worker به همه
        if let Some(session) = &mut self.session {
            let outgoing = self.voice_outbox.drain();
            for (seq, payload) in outgoing {
                session.send(&NetMessage::VoiceFrame {
                    player_id: session.player_id(),
                    sequence: seq,
                    payload,
                });
            }
        }

        // 2) پردازش پیام‌های ورودی
        for (from, message) in messages {
            match message {
                NetMessage::WorldSeed { seed } => {
                    tracing::info!("connected to host world seed {seed}");
                    self.enter_host_world(seed);
                }
                NetMessage::BlockEdit {
                    player_id,
                    position,
                    block,
                } => {
                    let host_edit_is_near_player =
                        self.remote_players.get(&player_id).is_some_and(|player| {
                            glam::Vec3::from_array([
                                position[0] as f32 + 0.5,
                                position[1] as f32 + 0.5,
                                position[2] as f32 + 0.5,
                            ])
                            .distance_squared(player.target)
                                <= 64.0
                        });
                    let is_host = self.session.as_ref().is_some_and(NetworkSession::is_host);
                    if is_host && !host_edit_is_near_player {
                        continue;
                    }
                    if let Some(world) = &mut self.world {
                        let block = match block {
                            0 => Block::Air,
                            1 => Block::Grass,
                            2 => Block::Dirt,
                            3 => Block::Stone,
                            4 => Block::Sand,
                            5 => Block::Wood,
                            6 => Block::Leaf,
                            7 => Block::Water,
                            8 => Block::Snow,
                            9 => Block::Sandstone,
                            10 => Block::Crystal,
                            _ => continue,
                        };
                        world.apply_remote_edit(position[0], position[1], position[2], block);
                    }
                }
                NetMessage::Chat { player_id, text } => {
                    tracing::info!("chat {player_id}: {text}");
                    self.chat_messages.push(format!("{player_id}: {text}"));
                    if self.chat_messages.len() > 64 {
                        self.chat_messages.remove(0);
                    }
                }
                NetMessage::PlayerJoin { player_id } => {
                    tracing::info!("player {player_id} joined");
                    if local_player.is_some_and(|(local_id, _)| local_id == player_id) {
                        continue;
                    }
                    self.remote_players
                        .entry(player_id)
                        .or_insert(RemotePlayer {
                            position: self.player.pos,
                            target: self.player.pos,
                            yaw: 0.0,
                        });
                    if self.session.as_ref().is_some_and(NetworkSession::is_host) {
                        let edits: Vec<_> = self
                            .world
                            .as_ref()
                            .map(|world| {
                                world
                                    .edits()
                                    .iter()
                                    .map(|(&(x, y, z), &block)| (x, y, z, block as u8))
                                    .collect()
                            })
                            .unwrap_or_default();
                        if let Some(session) = &mut self.session {
                            let player_id = session.player_id();
                            for (x, y, z, block) in edits {
                                session.queue_to_peer(
                                    from,
                                    NetMessage::BlockEdit {
                                        player_id,
                                        position: [x, y, z],
                                        block,
                                    },
                                );
                            }
                        }
                    }
                }
                NetMessage::PlayerLeave { player_id } => {
                    tracing::info!("player {player_id} left");
                    self.remote_players.remove(&player_id);
                    // صدای آن بازیکن هم از jitter buffer پاک می‌شود
                    if let Ok(mut inbox) = self.voice_inbox.lock() {
                        inbox.buffers.remove(&player_id);
                    }
                }
                NetMessage::TransformUpdate {
                    player_id,
                    position,
                    yaw,
                    ..
                } => {
                    let target = glam::Vec3::from_array(position);
                    if local_player
                        .is_some_and(|(local_id, is_host)| local_id == player_id && !is_host)
                    {
                        self.player.reconcile_position(target);
                        continue;
                    }
                    if local_player.is_some_and(|(local_id, _)| local_id == player_id) {
                        continue;
                    }
                    let remote = self
                        .remote_players
                        .entry(player_id)
                        .or_insert(RemotePlayer {
                            position: target,
                            target,
                            yaw,
                        });
                    remote.target = target;
                    remote.yaw = yaw;
                }
                NetMessage::EntityState {
                    entity_id,
                    position,
                    yaw,
                    state,
                } => {
                    if self
                        .session
                        .as_ref()
                        .is_some_and(|session| !session.is_host())
                    {
                        self.entities.apply_network_state(EntitySnapshot {
                            id: entity_id,
                            position: glam::Vec3::from_array(position),
                            yaw,
                            state,
                        });
                    }
                }
                NetMessage::VoiceFrame {
                    player_id,
                    sequence,
                    payload,
                } => {
                    if local_player.is_some_and(|(local_id, _)| local_id == player_id) {
                        continue;
                    }
                    if let Ok(mut inbox) = self.voice_inbox.lock() {
                        inbox.push(player_id, sequence, payload);
                    }
                }
            }
        }
        let disconnected = self
            .session
            .as_ref()
            .is_some_and(NetworkSession::connection_lost);
        if disconnected && self.guest_world_backup.is_some() {
            self.restore_guest_world(true);
        }
    }
}
