use super::{CameraUniform, Renderer};
use std::sync::Arc;
use std::time::Instant;
use winit::window::Window;

#[path = "passes/mod.rs"]
mod passes;

impl Renderer {
    pub async fn new(window: Arc<Window>) -> Self {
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

        let depth_format = wgpu::TextureFormat::Depth32Float;
        let (depth_texture, depth_view) =
            Self::create_depth_texture(&device, config.width, config.height, depth_format);
        let scene_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("scaled scene color"),
            size: wgpu::Extent3d {
                width: config.width,
                height: config.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: config.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let scene_view = scene_texture.create_view(&wgpu::TextureViewDescriptor::default());

        let tile_count = crate::world::block::TILE_COUNT;
        let layer_count = tile_count + 1;
        let tile_data = expand_tile_array(&crate::texture_gen::build_tile_array(), tile_count);
        let default_skin = default_skin_rgba();

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("block texture array"),
            size: wgpu::Extent3d {
                width: 64,
                height: 64,
                depth_or_array_layers: layer_count,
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
                bytes_per_row: Some(64 * 4),
                rows_per_image: Some(64),
            },
            wgpu::Extent3d {
                width: 64,
                height: 64,
                depth_or_array_layers: tile_count,
            },
        );
        queue.write_texture(
            wgpu::ImageCopyTexture {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d {
                    x: 0,
                    y: 0,
                    z: tile_count,
                },
                aspect: wgpu::TextureAspect::All,
            },
            &default_skin,
            wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(64 * 4),
                rows_per_image: Some(64),
            },
            wgpu::Extent3d {
                width: 64,
                height: 64,
                depth_or_array_layers: 1,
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

        let (chunk_pipeline, water_pipeline, shader, pipeline_layout) = passes::blocks::create(
            &device,
            config.format,
            depth_format,
            &camera_bgl,
            &texture_bgl,
        );

        let (sky_pipeline, sky_buffer, sky_bind_group) =
            passes::sky::create(&device, config.format);

        let (outline_pipeline, outline_buffer) = passes::outline::create(
            &device,
            config.format,
            depth_format,
            &shader,
            &pipeline_layout,
        );

        let (upscale_bgl, upscale_sampler, upscale_bind_group, upscale_pipeline) =
            passes::upscale::create(&device, config.format, &scene_view);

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
        let scene_width = config.width;
        let scene_height = config.height;

        tracing::info!(
            "wgpu ready: format={:?} size={}x{}",
            format,
            config.width,
            config.height
        );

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
            depth_texture,
            depth_view,
            depth_format,
            scene_texture,
            scene_view,
            render_scale: 1.0,
            scene_width,
            scene_height,
            chunk_pipeline,
            water_pipeline,
            sky_pipeline,
            sky_buffer,
            sky_bind_group,
            world_time: 0.0,
            outline_pipeline,
            outline_buffer,
            outline_vertex_count: 0,
            entity_vbuf: None,
            entity_ibuf: None,
            entity_index_count: 0,
            entity_vcap: 0,
            entity_icap: 0,
            upscale_pipeline,
            upscale_bind_group,
            upscale_bgl,
            upscale_sampler,
            camera_buffer,
            camera_bind_group,
            texture_bind_group,
            texture_array: texture,
            skin_preview: None,
            chunk_vbuf: None,
            chunk_ibuf: None,
            chunk_index_count: 0,
            chunk_vcap: 0,
            chunk_icap: 0,
            water_vbuf: None,
            water_ibuf: None,
            water_index_count: 0,
            water_vcap: 0,
            water_icap: 0,
        }
    }
}

fn expand_tile_array(source: &[u8], layers: u32) -> Vec<u8> {
    let mut expanded = vec![0; layers as usize * 64 * 64 * 4];
    for layer in 0..layers as usize {
        for y in 0..64usize {
            for x in 0..64usize {
                let src = layer * 16 * 16 * 4 + (y / 4 * 16 + x / 4) * 4;
                let dst = layer * 64 * 64 * 4 + (y * 64 + x) * 4;
                expanded[dst..dst + 4].copy_from_slice(&source[src..src + 4]);
            }
        }
    }
    expanded
}

fn default_skin_rgba() -> Vec<u8> {
    let mut pixels = vec![0; 64 * 64 * 4];
    for y in 0..64usize {
        for x in 0..64usize {
            let color = if y < 16 || (y >= 48 && x < 16) {
                [188, 139, 105, 255]
            } else if y < 32 {
                [60, 119, 166, 255]
            } else {
                [43, 63, 112, 255]
            };
            let index = (y * 64 + x) * 4;
            pixels[index..index + 4].copy_from_slice(&color);
        }
    }
    pixels
}
