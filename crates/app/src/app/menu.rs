use super::App;
use crate::gameplay::entities::EntitySystem;
use crate::gameplay::persistence;
use crate::gameplay::worlds;
use crate::ui::MenuScreen;
use crate::world::stream::ChunkStreamer;
use crate::world::World;

impl App {
    pub(crate) fn refresh_worlds(&mut self) {
        worlds::migrate_legacy();
        self.world_entries = worlds::list();
    }

    pub(crate) fn open_worlds(&mut self) {
        self.refresh_worlds();
        self.menu = MenuScreen::Worlds;
    }

    pub(crate) fn open_settings(&mut self) {
        self.menu = MenuScreen::Settings;
    }

    pub(crate) fn back_to_main(&mut self) {
        self.menu = MenuScreen::Main;
    }

    pub(crate) fn create_world(&mut self, name: String, seed: u32) {
        match worlds::create(&name, seed) {
            Ok(entry) => {
                self.refresh_worlds();
                self.play_world(&entry.name);
            }
            Err(err) => tracing::warn!("could not create world: {err}"),
        }
    }

    pub(crate) fn delete_world(&mut self, name: &str) {
        let _ = worlds::delete(name);
        if self.active_world.as_deref() == Some(name) {
            self.active_world = None;
        }
        self.refresh_worlds();
    }

    pub(crate) fn play_world(&mut self, name: &str) {
        let path = worlds::path_for(name);
        let (seed, edits, pos) = match persistence::load(&path) {
            Ok(save) => (save.seed, save.edits, save.player_pos),
            Err(_) => (1337, Default::default(), glam::Vec3::new(7.5, 20.0, 30.0)),
        };
        self.session = None;
        self.guest_world_backup = None;
        self.guest_player_backup = None;
        self.remote_players.clear();
        self.world = Some(World::with_edits(seed, edits));
        self.player.pos = pos;
        self.player.vel = glam::Vec3::ZERO;
        self.survival.respawn_point = pos;
        self.survival.stats = crate::gameplay::survival::SurvivalStats::new();
        let workers = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4)
            .clamp(2, 8);
        self.streamer = Some(ChunkStreamer::new(seed, workers));
        self.entities = EntitySystem::new();
        self.weather.reset(seed);
        self.active_world = Some(name.to_owned());
        self.menu = MenuScreen::Playing;
        self.set_paused(false);
        if let Some(r) = &mut self.renderer {
            r.upload_chunks(&[], &[]);
            r.upload_water(&[], &[]);
        }
        let (pcx, pcz) = self.chunk_of_player();
        if let (Some(world), Some(streamer)) = (&mut self.world, &mut self.streamer) {
            for (cx, cz) in world.missing_chunks(pcx, pcz, self.settings.render_distance) {
                let dist = (cx - pcx).pow(2) + (cz - pcz).pow(2);
                streamer.request_generate(cx, cz, dist);
            }
        }
    }
}
