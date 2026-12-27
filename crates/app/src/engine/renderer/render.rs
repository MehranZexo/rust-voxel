use super::{CameraUniform, Renderer, SkyUniform};
use crate::engine::camera::Camera;
use crate::ui::UiAction;

impl Renderer {
    pub fn render(
        &mut self,
        camera: &Camera,
        paused: bool,
        hud: &crate::ui::HudState,
        render_distance: i32,
        vsync: bool,
        resolution_scale: f32,
    ) -> UiAction {
        let _span = tracing::trace_span!("render.frame").entered();
        let now = std::time::Instant::now();
        let elapsed = now
            .duration_since(self.last_frame)
            .as_secs_f32()
            .clamp(0.0, 0.1);
        // One full daylight cycle now lasts about two minutes at 60 FPS.
        self.world_time = (self.world_time + elapsed * 0.05) % std::f32::consts::TAU;
        if self.frame_count > 0 {
            let dt = elapsed;
            if dt > 0.0001 && dt < 1.0 {
                let inst_fps = 1.0 / dt;
                self.fps_ema = if self.fps_ema == 0.0 {
                    inst_fps
                } else {
                    self.fps_ema * 0.9 + inst_fps * 0.1
                };
            }
        }
        self.last_frame = now;
        self.frame_count = self.frame_count.wrapping_add(1);

        let daylight = ((self.world_time.sin() + 0.22) / 0.34).clamp(0.0, 1.0);
        let fog_day = [0.64f32, 0.80, 0.97];
        let fog_night = [0.045f32, 0.065, 0.12];
        let fog_color = [
            fog_night[0] + (fog_day[0] - fog_night[0]) * daylight,
            fog_night[1] + (fog_day[1] - fog_night[1]) * daylight,
            fog_night[2] + (fog_day[2] - fog_night[2]) * daylight,
            1.0,
        ];
        let vp = camera.view_proj();
        let uniform = CameraUniform {
            view_proj: vp.to_cols_array_2d(),
            eye: [camera.position.x, camera.position.y, camera.position.z, 0.0],
            fog: [
                crate::world::chunk::CHUNK_SIZE as f32 * 1.5,
                crate::world::chunk::CHUNK_SIZE as f32 * (render_distance as f32 + 1.0),
                self.world_time.sin(),
                self.world_time.cos(),
            ],
            fog_color,
        };
        self.queue
            .write_buffer(&self.camera_buffer, 0, bytemuck::bytes_of(&uniform));

        let frame = match self.surface.get_current_texture() {
            Ok(f) => f,
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                self.surface.configure(&self.device, &self.config);
                return UiAction::None;
            }
            Err(wgpu::SurfaceError::OutOfMemory) => {
                tracing::error!("GPU OOM");
                std::process::exit(1);
            }
            Err(e) => {
                tracing::warn!("surface error: {e:?}");
                return UiAction::None;
            }
        };

        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("main"),
            });

        let sky_uniform = SkyUniform {
            inverse_view_proj: vp.inverse().to_cols_array_2d(),
            eye: [camera.position.x, camera.position.y, camera.position.z, 1.0],
            params: [
                self.world_time,
                self.scene_height as f32,
                self.scene_width as f32,
                0.0,
            ],
        };
        self.queue
            .write_buffer(&self.sky_buffer, 0, bytemuck::bytes_of(&sky_uniform));
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("sky gradient"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.scene_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(self.clear_color),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.sky_pipeline);
            pass.set_bind_group(0, &self.sky_bind_group, &[]);
            pass.draw(0..3, 0..1);
        }

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("scene"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.scene_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            if let (Some(vbuf), Some(ibuf)) = (&self.chunk_vbuf, &self.chunk_ibuf) {
                pass.set_pipeline(&self.chunk_pipeline);
                pass.set_bind_group(0, &self.camera_bind_group, &[]);
                pass.set_bind_group(1, &self.texture_bind_group, &[]);
                pass.set_vertex_buffer(0, vbuf.slice(..));
                pass.set_index_buffer(ibuf.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..self.chunk_index_count, 0, 0..1);
            }
            if let (Some(vbuf), Some(ibuf)) = (&self.entity_vbuf, &self.entity_ibuf) {
                pass.set_pipeline(&self.chunk_pipeline);
                pass.set_bind_group(0, &self.camera_bind_group, &[]);
                pass.set_bind_group(1, &self.texture_bind_group, &[]);
                pass.set_vertex_buffer(0, vbuf.slice(..));
                pass.set_index_buffer(ibuf.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..self.entity_index_count, 0, 0..1);
            }
        }

        // Transparent blocks render after opaque geometry with depth writes off.
        // Chunk meshes are uploaded far-to-near so blended water layers compose
        // consistently when viewed across several chunks.
        if let (Some(vbuf), Some(ibuf)) = (&self.water_vbuf, &self.water_ibuf) {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("transparent water"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.scene_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.water_pipeline);
            pass.set_bind_group(0, &self.camera_bind_group, &[]);
            pass.set_bind_group(1, &self.texture_bind_group, &[]);
            pass.set_vertex_buffer(0, vbuf.slice(..));
            pass.set_index_buffer(ibuf.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..self.water_index_count, 0, 0..1);
        }

        if self.outline_vertex_count > 0 {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("block outline"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.scene_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.outline_pipeline);
            pass.set_bind_group(0, &self.camera_bind_group, &[]);
            pass.set_bind_group(1, &self.texture_bind_group, &[]);
            pass.set_vertex_buffer(0, self.outline_buffer.slice(..));
            pass.draw(0..self.outline_vertex_count, 0..1);
        }

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("resolution upscale"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.upscale_pipeline);
            pass.set_bind_group(0, &self.upscale_bind_group, &[]);
            pass.draw(0..3, 0..1);
        }

        let (ui_action, user_cmd_bufs) = self.render_ui(
            &mut encoder,
            &view,
            paused,
            hud,
            render_distance,
            vsync,
            resolution_scale,
        );
        self.queue.submit(
            user_cmd_bufs
                .into_iter()
                .chain(std::iter::once(encoder.finish())),
        );
        frame.present();

        ui_action
    }
}
