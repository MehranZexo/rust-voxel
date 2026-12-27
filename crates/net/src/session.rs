use super::protocol::Message;
use super::transport::{Transport, UdpTransport};
use std::collections::{HashMap, VecDeque};
use std::io;
use std::net::SocketAddr;
use std::time::Instant;

pub struct Session {
    transport: UdpTransport,
    server: Option<SocketAddr>,
    peers: HashMap<SocketAddr, u32>,
    peer_transforms: HashMap<SocketAddr, ([f32; 3], Instant)>,
    pending: VecDeque<(SocketAddr, Message)>,
    player_id: u32,
    seed: u32,
    send_elapsed: f32,
    last_tick: Instant,
    last_rx: Instant,
    join_elapsed: f32,
    welcomed: bool,
}

impl Session {
    pub fn host(port: u16, player_id: u32, seed: u32) -> io::Result<Self> {
        Ok(Self {
            transport: UdpTransport::bind(([0, 0, 0, 0], port).into())?,
            server: None,
            peers: HashMap::new(),
            peer_transforms: HashMap::new(),
            pending: VecDeque::new(),
            player_id,
            seed,
            send_elapsed: 0.0,
            last_tick: Instant::now(),
            last_rx: Instant::now(),
            join_elapsed: 0.0,
            welcomed: true,
        })
    }
    pub fn join(server: SocketAddr, player_id: u32) -> io::Result<Self> {
        let mut transport = UdpTransport::bind(([0, 0, 0, 0], 0).into())?;
        transport.send(server, &Message::PlayerJoin { player_id })?;
        Ok(Self {
            transport,
            server: Some(server),
            peers: HashMap::new(),
            peer_transforms: HashMap::new(),
            pending: VecDeque::new(),
            player_id,
            seed: 0,
            send_elapsed: 0.0,
            last_tick: Instant::now(),
            last_rx: Instant::now(),
            join_elapsed: 0.0,
            welcomed: false,
        })
    }
    pub fn is_host(&self) -> bool {
        self.server.is_none()
    }
    pub fn player_id(&self) -> u32 {
        self.player_id
    }
    pub fn peers(&self) -> usize {
        self.peers.len()
    }
    pub fn queue_to_peer(&mut self, peer: SocketAddr, message: Message) -> bool {
        if self.server.is_none() && self.peers.contains_key(&peer) {
            self.pending.push_back((peer, message));
            true
        } else {
            false
        }
    }
    pub fn connection_lost(&self) -> bool {
        self.server.is_some() && self.last_rx.elapsed().as_secs_f32() > 5.0
    }

    pub fn send(&mut self, message: &Message) {
        if let Some(server) = self.server {
            let _ = self.transport.send(server, message);
        } else {
            for peer in self.peers.keys().copied() {
                let _ = self.transport.send(peer, message);
            }
        }
    }

    pub fn tick(&mut self, position: [f32; 3], yaw: f32, pitch: f32) -> Vec<(SocketAddr, Message)> {
        let elapsed = self.last_tick.elapsed().as_secs_f32().min(0.1);
        self.last_tick = Instant::now();
        self.send_elapsed += elapsed;
        if let Some(server) = self.server {
            if !self.welcomed {
                self.join_elapsed += elapsed;
                if self.join_elapsed >= 1.0 {
                    self.join_elapsed = 0.0;
                    let _ = self.transport.send(
                        server,
                        &Message::PlayerJoin {
                            player_id: self.player_id,
                        },
                    );
                }
            }
        }
        for _ in 0..64 {
            let Some((peer, message)) = self.pending.pop_front() else {
                break;
            };
            if let Err(error) = self.transport.send(peer, &message) {
                if error.kind() == io::ErrorKind::WouldBlock {
                    self.pending.push_front((peer, message));
                    break;
                }
            }
        }
        if self.send_elapsed >= 0.05 {
            self.send_elapsed %= 0.05;
            self.send(&Message::TransformUpdate {
                player_id: self.player_id,
                position,
                yaw,
                pitch,
            });
        }
        let incoming = self.transport.receive().unwrap_or_default();
        if !incoming.is_empty() {
            self.last_rx = Instant::now();
        }
        let mut events = Vec::new();
        for (from, message) in incoming {
            if self.server.is_none() {
                match &message {
                    Message::PlayerJoin { player_id } => {
                        if self.peers.contains_key(&from) {
                            let existing: Vec<_> = self
                                .peers
                                .iter()
                                .filter(|(peer, _)| **peer != from)
                                .map(|(_, &id)| id)
                                .collect();
                            let _ = self.transport.send(
                                from,
                                &Message::PlayerJoin {
                                    player_id: self.player_id,
                                },
                            );
                            for existing_id in existing {
                                let _ = self.transport.send(
                                    from,
                                    &Message::PlayerJoin {
                                        player_id: existing_id,
                                    },
                                );
                            }
                            let _ = self
                                .transport
                                .send(from, &Message::WorldSeed { seed: self.seed });
                            continue;
                        }
                        let existing: Vec<_> = self
                            .peers
                            .iter()
                            .map(|(&address, &id)| (address, id))
                            .collect();
                        for &(peer, _) in &existing {
                            let _ = self.transport.send(
                                peer,
                                &Message::PlayerJoin {
                                    player_id: *player_id,
                                },
                            );
                        }
                        let _ = self.transport.send(
                            from,
                            &Message::PlayerJoin {
                                player_id: self.player_id,
                            },
                        );
                        for &(_, existing_id) in &existing {
                            let _ = self.transport.send(
                                from,
                                &Message::PlayerJoin {
                                    player_id: existing_id,
                                },
                            );
                        }
                        self.peers.insert(from, *player_id);
                        self.peer_transforms.remove(&from);
                        let _ = self
                            .transport
                            .send(from, &Message::WorldSeed { seed: self.seed });
                        events.push((
                            from,
                            Message::PlayerJoin {
                                player_id: *player_id,
                            },
                        ));
                    }
                    Message::PlayerLeave { player_id } => {
                        if self.peers.get(&from) != Some(player_id) {
                            continue;
                        }
                        self.peers.remove(&from);
                        self.peer_transforms.remove(&from);
                        for peer in self.peers.keys().copied() {
                            let _ = self.transport.send(peer, &message);
                        }
                        events.push((from, message));
                    }
                    Message::TransformUpdate {
                        player_id,
                        mut position,
                        yaw,
                        pitch,
                    } => {
                        let Some(&expected_id) = self.peers.get(&from) else {
                            continue;
                        };
                        if *player_id != expected_id
                            || !position.iter().all(|value| value.is_finite())
                        {
                            continue;
                        }

                        let now = Instant::now();
                        if let Some((previous, received_at)) = self.peer_transforms.get(&from) {
                            let dt = now
                                .duration_since(*received_at)
                                .as_secs_f32()
                                .clamp(0.05, 0.5);
                            let delta = [
                                position[0] - previous[0],
                                position[1] - previous[1],
                                position[2] - previous[2],
                            ];
                            let distance =
                                (delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2])
                                    .sqrt();
                            let max_step = 8.5 * dt + 0.75;
                            if distance > max_step && distance > f32::EPSILON {
                                let scale = max_step / distance;
                                position = [
                                    previous[0] + delta[0] * scale,
                                    previous[1] + delta[1] * scale,
                                    previous[2] + delta[2] * scale,
                                ];
                            }
                        }
                        self.peer_transforms.insert(from, (position, now));
                        let authoritative = Message::TransformUpdate {
                            player_id: *player_id,
                            position,
                            yaw: if yaw.is_finite() { *yaw } else { 0.0 },
                            pitch: if pitch.is_finite() {
                                pitch.clamp(-1.5, 1.5)
                            } else {
                                0.0
                            },
                        };
                        for peer in self.peers.keys().copied() {
                            let _ = self.transport.send(peer, &authoritative);
                        }
                        events.push((from, authoritative));
                    }
                    Message::BlockEdit { .. }
                    | Message::VoiceFrame { .. }
                    | Message::Chat { .. } => {
                        let Some(&expected_id) = self.peers.get(&from) else {
                            continue;
                        };
                        let claimed_id = match &message {
                            Message::BlockEdit { player_id, .. }
                            | Message::VoiceFrame { player_id, .. }
                            | Message::Chat { player_id, .. } => Some(*player_id),
                            _ => None,
                        };
                        if claimed_id.is_some_and(|player_id| player_id != expected_id) {
                            continue;
                        }
                        for peer in self.peers.keys().copied() {
                            let _ = self.transport.send(peer, &message);
                        }
                        events.push((from, message));
                    }
                    Message::EntityState { .. } | Message::WorldSeed { .. } => {}
                }
            } else if Some(from) == self.server {
                if matches!(&message, Message::WorldSeed { .. }) {
                    self.welcomed = true;
                    self.join_elapsed = 0.0;
                }
                events.push((from, message));
            }
        }
        events
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.send(&Message::PlayerLeave {
            player_id: self.player_id,
        });
    }
}
