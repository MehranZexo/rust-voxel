use super::App;
use crate::world::lod::desired_lod;
use crate::world::stream::JobResult;

impl App {
    pub(crate) fn update_world_streaming(&mut self) {
        let (pcx, pcz) = self.chunk_of_player();
        let mut upload = false;

        let _stream_span = tracing::trace_span!("world.stream_update", pcx, pcz).entered();
        if let (Some(world), Some(streamer)) = (&mut self.world, &mut self.streamer) {
            // 1) پردازش نتایج streamer
            for res in streamer.poll_results() {
                match res {
                    JobResult::Generated { cx, cz, chunk } => {
                        let near = (cx - pcx).abs() <= self.settings.render_distance + 2
                            && (cz - pcz).abs() <= self.settings.render_distance + 2;
                        if near {
                            if world.insert_generated(cx, cz, chunk) {
                                self.entities.on_chunk_generated(world, cx, cz, world.seed);
                            }
                        }
                    }
                    JobResult::Meshed {
                        cx,
                        cz,
                        version,
                        verts,
                        idxs,
                        water_verts,
                        water_idxs,
                    } => {
                        if world.accept_mesh(cx, cz, version, verts, idxs, water_verts, water_idxs)
                        {
                            upload = true;
                        }
                    }
                }
            }

            // 2) تخلیه چانک‌های دور
            if !world
                .unload_far(pcx, pcz, self.settings.render_distance + 2)
                .is_empty()
            {
                upload = true;
            }

            // 3) درخواست تولید چانک‌های جدید
            for (cx, cz) in world.missing_chunks(pcx, pcz, self.settings.render_distance) {
                let dist = (cx - pcx).pow(2) + (cz - pcz).pow(2);
                streamer.request_generate(cx, cz, dist);
            }

            // 4) تازه‌سازی LOD: چانک‌هایی که LOD مطلوبشان عوض شده دوباره mesh شوند
            world.refresh_lod(pcx, pcz);

            // 5) درخواست mesh چانک‌های dirty
            for (cx, cz, ver) in world.dirty_jobs() {
                if streamer.mesh_in_flight(cx, cz, ver) {
                    continue;
                }
                if let Some(center) = world.center_chunk(cx, cz) {
                    let dist = (cx - pcx).pow(2) + (cz - pcz).pow(2);
                    let lod_level = desired_lod(dist);
                    let neigh = world.neighborhood(cx, cz, lod_level);
                    world.set_mesh_lod(cx, cz, lod_level);
                    streamer.request_mesh(cx, cz, ver, dist, center, neigh);
                }
            }
        }

        if upload {
            self.rebuild_and_upload();
        }
    }
}
