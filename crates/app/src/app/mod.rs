mod events;
mod network;
mod streaming;

use crate::engine::audio::AudioInfo;
use crate::engine::renderer::Renderer;
use crate::gameplay::entities::EntitySystem;
use crate::gameplay::inventory::Inventory;
use crate::gameplay::persistence;
use crate::gameplay::player::PlayerController;
use crate::gameplay::settings::Settings;
use crate::gameplay::weather::WeatherSystem;
use crate::world::block::Block;
use crate::world::chunk::CHUNK_SIZE;
use crate::world::raycast;
use crate::world::stream::ChunkStreamer;
use crate::world::World;
use net::{Message as NetMessage, Session as NetworkSession};
use std::collections::{HashMap, HashSet};
use std::time::Instant;
use winit::event::MouseButton;
use winit::keyboard::KeyCode;

pub(crate) struct App {
    pub(crate) renderer: Option<Renderer>,
    pub(crate) player: PlayerController,
    pub(crate) world: Option<World>,
    pub(crate) guest_world_backup: Option<World>,
    pub(crate) guest_player_backup: Option<PlayerController>,
    pub(crate) streamer: Option<ChunkStreamer>,
    pub(crate) keys: HashSet<KeyCode>,
    pub(crate) last_time: Instant,
    pub(crate) paused: bool,
    pub(crate) main_menu: bool,
    pub(crate) inventory: Inventory,
    pub(crate) inventory_open: bool,
    pub(crate) player_skin_path: Option<String>,
    pub(crate) settings: Settings,
    pub(crate) entities: EntitySystem,
    pub(crate) entity_sync_timer: f32,
    pub(crate) weather: WeatherSystem,
    pub(crate) third_person: bool,
    pub(crate) left_mouse_held: bool,
    pub(crate) breaking_target: Option<glam::IVec3>,
    pub(crate) break_time: f32,
    pub(crate) session: Option<NetworkSession>,
    pub(crate) chat_open: bool,
    pub(crate) chat_messages: Vec<String>,
    pub(crate) connection_lost_notice: bool,
    pub(crate) remote_players: HashMap<u32, RemotePlayer>,
    pub(crate) audio: Option<AudioInfo>,
    pub(crate) debug_visible: bool,
}

pub(crate) struct RemotePlayer {
    pub(crate) position: glam::Vec3,
    pub(crate) target: glam::Vec3,
    pub(crate) yaw: f32,
}

pub(super) fn block_name(b: Block) -> &'static str {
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

impl App {
    pub(crate) fn new() -> Self {
        Self {
            renderer: None,
            player: PlayerController::new(),
            world: None,
            guest_world_backup: None,
            guest_player_backup: None,
            streamer: None,
            keys: HashSet::new(),
            last_time: Instant::now(),
            paused: false,
            main_menu: true,
            inventory: Inventory::default(),
            inventory_open: false,
            player_skin_path: None,
            settings: Settings::load(std::path::Path::new("settings.toml")),
            entities: EntitySystem::new(),
            entity_sync_timer: 0.0,
            weather: WeatherSystem::new(1337),
            third_person: false,
            left_mouse_held: false,
            breaking_target: None,
            break_time: 0.0,
            session: None,
            chat_open: false,
            chat_messages: Vec::new(),
            connection_lost_notice: false,
            remote_players: HashMap::new(),
            audio: None,
            debug_visible: false,
        }
    }
    pub(crate) fn select_slot(&mut self, slot: usize) {
        self.inventory.select(slot);
    }
    pub(crate) fn apply_player_skin(&mut self, path: &str) {
        match crate::gameplay::skin::load_skin(path) {
            Ok((resolved, pixels)) => {
                if let Some(renderer) = &mut self.renderer {
                    if let Err(error) = renderer.set_player_skin(&pixels) {
                        tracing::error!("could not upload player skin: {error}");
                        return;
                    }
                }
                let path = resolved.to_string_lossy().into_owned();
                let _ = std::fs::write("player_skin.path", &path);
                self.player_skin_path = Some(path);
                tracing::info!("loaded player skin");
            }
            Err(error) => tracing::warn!("could not load player skin: {error}"),
        }
    }
    pub(crate) fn save_world(&self) {
        if let Some(world) = &self.world {
            if let Err(err) =
                persistence::save(std::path::Path::new("world.dat"), world, &self.player)
            {
                tracing::error!("could not save world.dat: {err}");
            } else {
                tracing::info!("saved world.dat");
            }
        }
    }
    pub(crate) fn prepare_for_exit(&mut self) {
        if self.guest_world_backup.is_some() {
            self.restore_guest_world(false);
        } else if self
            .session
            .as_ref()
            .is_some_and(|session| !session.is_host())
        {
            self.session = None;
        }
    }
    pub(crate) fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
        self.keys.clear();
        if let Some(r) = &self.renderer {
            r.set_paused(paused);
        }
    }
    pub(crate) fn chunk_of_player(&self) -> (i32, i32) {
        (
            self.player.pos.x.div_euclid(CHUNK_SIZE as f32) as i32,
            self.player.pos.z.div_euclid(CHUNK_SIZE as f32) as i32,
        )
    }
    pub(crate) fn rebuild_and_upload(&mut self) {
        if let (Some(world), Some(r)) = (&mut self.world, &mut self.renderer) {
            crate::world::render_upload::upload_world_meshes(world, self.player.eye_pos(), r);
        }
    }
    pub(crate) fn handle_mouse_click(&mut self, button: MouseButton) {
        if self.paused {
            return;
        }
        if button == MouseButton::Left {
            self.left_mouse_held = true;
            return;
        }
        let origin = self.player.eye_pos();
        let dir = self.player.forward();
        let selected = self.inventory.selected_block();
        {
            let world = match &mut self.world {
                Some(w) => w,
                None => return,
            };
            let hit = match raycast::raycast(world, origin, dir, 6.0) {
                Some(h) => h,
                None => return,
            };
            match button {
                MouseButton::Left => {}
                MouseButton::Right => {
                    let p = hit.pos + hit.normal;
                    if let Some(session) = &mut self.session {
                        session.send(&NetMessage::BlockEdit {
                            player_id: session.player_id(),
                            position: [p.x, p.y, p.z],
                            block: selected as u8,
                        });
                        if !session.is_host() {
                            return;
                        }
                    }
                    world.set_block(p.x, p.y, p.z, selected);
                }
                _ => {}
            }
        }
    }
}
