// ============================================================
// SECTION 1: Imports
// ============================================================
use bytemuck::{Pod, Zeroable};
use std::sync::Arc;
use std::time::Instant;
use winit::dpi::PhysicalSize;
use winit::window::Window;

use crate::engine::camera::Camera;
use crate::world::meshing::BlockVertex;

// ============================================================
// SECTION 2: FrameStats (public, returned to caller)
// ============================================================
#[derive(Debug, Clone, Copy)]
pub struct FrameStats {
    pub fps: f32,
    pub frame_count: u64,
}

// ============================================================
// SECTION 3: CameraUniform (GPU-side struct)
// ============================================================
#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct CameraUniform {
    view_proj: [[f32; 4]; 4],
    eye: [f32; 4],
    fog: [f32; 4],
    fog_color: [f32; 4],
}

// ============================================================
// SECTION 4: Renderer struct definition
// ============================================================
pub struct Renderer {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,

    // egui state
    egui_ctx: egui::Context,
    egui_state: egui_winit::State,
    egui_renderer: egui_wgpu::Renderer,

    // frame timing
    last_frame: Instant,
    fps_ema: f32,
    frame_count: u64,

    // scene
    clear_color: wgpu::Color,

    // chunk pipeline resources
    chunk_pipeline: wgpu::RenderPipeline,
    camera_buffer: wgpu::Buffer,
    camera_bind_group: wgpu::BindGroup,
    texture_bind_group: wgpu::BindGroup,

    // chunk geometry (uploaded via upload_chunks)
    chunk_vbuf: Option<wgpu::Buffer>,
    chunk_ibuf: Option<wgpu::Buffer>,
    chunk_index_count: u32,
}

// ============================================================
// SECTION 5: Renderer::new  (async constructor)
// ============================================================
impl Renderer {
    pub async fn new(window: Arc<Window>) -> Self {
        // --------------------------------------------------------
        // SUBSECTION 5.1: wgpu instance, surface, adapter, device
        // --------------------------------------------------------
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            ..Default::default()
        });

        let surface = instance
            .create_surface(window.clone())
            .expect("failed to create surface");

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .expect("no adapter");

        tracing::info!("adapter: {:?}", adapter.get_info());

        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default(), None)
            .await
            .expect("request device");

        // --------------------------------------------------------
        // SUBSECTION 5.2: Surface configuration
        // --------------------------------------------------------
        let size = window.inner_size();
        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(caps.formats[0]);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::AutoVsync,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        // --------------------------------------------------------
        // SUBSECTION 5.3: Block texture array (procedural 16x16 tiles)
        // --------------------------------------------------------
        let tile_count = crate::world::block_registry::TILE_COUNT;
        let tile_data = crate::texture_gen::build_tile_array();

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("block texture array"),
            size: wgpu::Extent3d {
                width: 16,
                height: 16,
                depth_or_array_layers: tile_count,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        queue.write_texture(
            wgpu::ImageCopyTexture {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &tile_data,
            wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(16 * 4),
                rows_per_image: Some(16),
            },
            wgpu::Extent3d {
                width: 16,
                height: 16,
                depth_or_array_layers: tile_count,
            },
        );

        let texture_view = texture.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        });

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("block sampler"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        // --------------------------------------------------------
        // SUBSECTION 5.4: Camera uniform buffer + bind group
        // --------------------------------------------------------
        let camera_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("camera uniform"),
            size: std::mem::size_of::<CameraUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let camera_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("camera bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let camera_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("camera bg"),
            layout: &camera_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: camera_buffer.as_entire_binding(),
            }],
        });

        // --------------------------------------------------------
        // SUBSECTION 5.5: Texture bind group
        // --------------------------------------------------------
        let texture_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("texture bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2Array,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });

        let texture_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("texture bg"),
            layout: &texture_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&texture_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });

        // --------------------------------------------------------
        // SUBSECTION 5.6: Chunk render pipeline
        //   NOTE: wgpu 22 requires `compilation_options` in both
        //         VertexState and FragmentState, and `cache` in
        //         RenderPipelineDescriptor.
        // --------------------------------------------------------
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("block shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/block.wgsl").into()),
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("chunk pipeline layout"),
            bind_group_layouts: &[&camera_bgl, &texture_bgl],
            push_constant_ranges: &[],
        });

        let chunk_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("chunk pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: "vs_main",
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[BlockVertex::desc()],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: "fs_main",
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None, // <<< FIX: wgpu 22 required field
        });

        // --------------------------------------------------------
        // SUBSECTION 5.7: egui
        // --------------------------------------------------------
        let egui_ctx = egui::Context::default();
        let egui_state = egui_winit::State::new(
            egui_ctx.clone(),
            egui::ViewportId::ROOT,
            window.as_ref(),
            Some(window.scale_factor() as f32),
            None,
            None,
        );
        let egui_renderer = egui_wgpu::Renderer::new(&device, format, None, 1, false);

        tracing::info!(
            "wgpu ready: format={:?} size={}x{}",
            format,
            config.width,
            config.height
        );

        // --------------------------------------------------------
        // SUBSECTION 5.8: Build Renderer
        // --------------------------------------------------------
        Self {
            window,
            surface,
            device,
            queue,
            config,
            egui_ctx,
            egui_state,
            egui_renderer,
            last_frame: Instant::now(),
            fps_ema: 0.0,
            frame_count: 0,
            clear_color: wgpu::Color {
                r: 0.55,
                g: 0.72,
                b: 0.92,
                a: 1.0,
            },
            chunk_pipeline,
            camera_buffer,
            camera_bind_group,
            texture_bind_group,
            chunk_vbuf: None,
            chunk_ibuf: None,
            chunk_index_count: 0,
        }
    }
}

// ============================================================
// SECTION 6: Window & event helpers
// ============================================================
impl Renderer {
    pub fn request_redraw(&self) {
        self.window.request_redraw();
    }

    pub fn resize(&mut self, new_size: PhysicalSize<u32>) {
        if new_size.width > 0 && new_size.height > 0 {
            self.config.width = new_size.width;
            self.config.height = new_size.height;
            self.surface.configure(&self.device, &self.config);
        }
    }

    pub fn on_window_event(&mut self, event: &winit::event::WindowEvent) -> bool {
        self.egui_state
            .on_window_event(&self.window, event)
            .consumed
    }

    pub fn stats(&self) -> FrameStats {
        FrameStats {
            fps: self.fps_ema,
            frame_count: self.frame_count,
        }
    }

    pub fn wait_idle(&self) {
        let _ = self.device.poll(wgpu::Maintain::Wait);
    }

    pub fn aspect(&self) -> f32 {
        self.config.width as f32 / self.config.height.max(1) as f32
    }
}

// ============================================================
// SECTION 7: Chunk geometry upload
// ============================================================
impl Renderer {
    pub fn upload_chunks(&mut self, verts: &[BlockVertex], idxs: &[u32]) {
        if verts.is_empty() || idxs.is_empty() {
            self.chunk_vbuf = None;
            self.chunk_ibuf = None;
            self.chunk_index_count = 0;
            return;
        }

        // vertex buffer
        let vbuf = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("chunk vbuf"),
            size: (verts.len() * std::mem::size_of::<BlockVertex>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: true,
        });
        {
            let mut view = vbuf.slice(..).get_mapped_range_mut();
            view.copy_from_slice(bytemuck::cast_slice(verts));
        }
        vbuf.unmap();

        // index buffer
        let ibuf = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("chunk ibuf"),
            size: (idxs.len() * std::mem::size_of::<u32>()) as u64,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: true,
        });
        {
            let mut view = ibuf.slice(..).get_mapped_range_mut();
            view.copy_from_slice(bytemuck::cast_slice(idxs));
        }
        ibuf.unmap();

        self.chunk_vbuf = Some(vbuf);
        self.chunk_ibuf = Some(ibuf);
        self.chunk_index_count = idxs.len() as u32;
    }
}

// ============================================================
// SECTION 8: render()
// ============================================================
impl Renderer {
    pub fn render(&mut self, camera: &Camera) {
        // --------------------------------------------------------
        // SUBSECTION 8.1: Frame stats (FPS)
        // --------------------------------------------------------
        let now = Instant::now();
        if self.frame_count > 0 {
            let dt = now.duration_since(self.last_frame).as_secs_f32();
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

        // --------------------------------------------------------
        // SUBSECTION 8.2: Update camera uniform
        // --------------------------------------------------------
        let vp = camera.view_proj();
        let uniform = CameraUniform {
            view_proj: vp.to_cols_array_2d(),
            eye: [camera.position.x, camera.position.y, camera.position.z, 0.0],
            fog: [20.0, 80.0, 0.0, 0.0],
            fog_color: [0.55, 0.72, 0.92, 1.0],
        };
        self.queue
            .write_buffer(&self.camera_buffer, 0, bytemuck::bytes_of(&uniform));

        // --------------------------------------------------------
        // SUBSECTION 8.3: Acquire swapchain frame
        // --------------------------------------------------------
        let frame = match self.surface.get_current_texture() {
            Ok(f) => f,
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                self.surface.configure(&self.device, &self.config);
                return;
            }
            Err(wgpu::SurfaceError::OutOfMemory) => {
                tracing::error!("GPU OOM");
                std::process::exit(1);
            }
            Err(e) => {
                tracing::warn!("surface error: {e:?}");
                return;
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

        // --------------------------------------------------------
        // SUBSECTION 8.4: Scene render pass (clear + chunks)
        // --------------------------------------------------------
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("scene"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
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

            if let (Some(vbuf), Some(ibuf)) = (&self.chunk_vbuf, &self.chunk_ibuf) {
                pass.set_pipeline(&self.chunk_pipeline);
                pass.set_bind_group(0, &self.camera_bind_group, &[]);
                pass.set_bind_group(1, &self.texture_bind_group, &[]);
                pass.set_vertex_buffer(0, vbuf.slice(..));
                pass.set_index_buffer(ibuf.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..self.chunk_index_count, 0, 0..1);
            }
        }

        // --------------------------------------------------------
        // SUBSECTION 8.5: egui frame build + upload
        // --------------------------------------------------------
        let raw_input = self.egui_state.take_egui_input(&self.window);
        let fps_for_ui = self.fps_ema;
        let frames_for_ui = self.frame_count;
        let full_output = self.egui_ctx.run(raw_input, |ctx| {
            crate::ui::debug_panel(ctx, fps_for_ui, frames_for_ui);
        });
        self.egui_state
            .handle_platform_output(&self.window, full_output.platform_output);

        let pixels_per_point = full_output.pixels_per_point;
        let tris = self
            .egui_ctx
            .tessellate(full_output.shapes, pixels_per_point);

        for (id, delta) in &full_output.textures_delta.set {
            self.egui_renderer
                .update_texture(&self.device, &self.queue, *id, delta);
        }

        let screen_desc = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [self.config.width, self.config.height],
            pixels_per_point,
        };

        let user_cmd_bufs = self.egui_renderer.update_buffers(
            &self.device,
            &self.queue,
            &mut encoder,
            &tris,
            &screen_desc,
        );

        // --------------------------------------------------------
        // SUBSECTION 8.6: egui render pass (load existing scene)
        // --------------------------------------------------------
        {
            let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("egui"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            let mut pass = pass.forget_lifetime();
            self.egui_renderer.render(&mut pass, &tris, &screen_desc);
        }

        for id in &full_output.textures_delta.free {
            self.egui_renderer.free_texture(id);
        }

        // --------------------------------------------------------
        // SUBSECTION 8.7: Submit + present
        // --------------------------------------------------------
        self.queue.submit(
            user_cmd_bufs
                .into_iter()
                .chain(std::iter::once(encoder.finish())),
        );
        frame.present();
    }
}
