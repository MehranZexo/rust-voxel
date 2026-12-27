mod pipeline;
mod render;
mod ui_pass;
mod upload;

use bytemuck::{Pod, Zeroable};
use std::sync::Arc;
use std::time::Instant;
use winit::dpi::PhysicalSize;
use winit::window::CursorGrabMode;
use winit::window::Window;

#[derive(Debug, Clone, Copy)]
pub struct FrameStats {
    pub fps: f32,
    pub frame_count: u64,
}

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct CameraUniform {
    view_proj: [[f32; 4]; 4],
    eye: [f32; 4],
    fog: [f32; 4],
    fog_color: [f32; 4],
}

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
pub(crate) struct SkyUniform {
    inverse_view_proj: [[f32; 4]; 4],
    eye: [f32; 4],
    params: [f32; 4],
}

pub struct Renderer {
    pub(crate) window: Arc<Window>,
    pub(crate) surface: wgpu::Surface<'static>,
    pub(crate) device: wgpu::Device,
    pub(crate) queue: wgpu::Queue,
    pub(crate) config: wgpu::SurfaceConfiguration,

    pub(crate) egui_ctx: egui::Context,
    pub(crate) egui_state: egui_winit::State,
    pub(crate) egui_renderer: egui_wgpu::Renderer,

    pub(crate) last_frame: Instant,
    pub(crate) fps_ema: f32,
    pub(crate) frame_count: u64,

    pub(crate) clear_color: wgpu::Color,

    pub(crate) depth_texture: wgpu::Texture,
    pub(crate) depth_view: wgpu::TextureView,
    pub(crate) depth_format: wgpu::TextureFormat,
    pub(crate) scene_texture: wgpu::Texture,
    pub(crate) scene_view: wgpu::TextureView,
    pub(crate) render_scale: f32,
    pub(crate) scene_width: u32,
    pub(crate) scene_height: u32,

    pub(crate) chunk_pipeline: wgpu::RenderPipeline,
    pub(crate) water_pipeline: wgpu::RenderPipeline,
    pub(crate) sky_pipeline: wgpu::RenderPipeline,
    pub(crate) sky_buffer: wgpu::Buffer,
    pub(crate) sky_bind_group: wgpu::BindGroup,
    pub(crate) world_time: f32,
    pub(crate) outline_pipeline: wgpu::RenderPipeline,
    pub(crate) outline_buffer: wgpu::Buffer,
    pub(crate) outline_vertex_count: u32,
    pub(crate) entity_vbuf: Option<wgpu::Buffer>,
    pub(crate) entity_ibuf: Option<wgpu::Buffer>,
    pub(crate) entity_index_count: u32,
    pub(crate) entity_vcap: u64,
    pub(crate) entity_icap: u64,
    pub(crate) upscale_pipeline: wgpu::RenderPipeline,
    pub(crate) upscale_bind_group: wgpu::BindGroup,
    pub(crate) upscale_bgl: wgpu::BindGroupLayout,
    pub(crate) upscale_sampler: wgpu::Sampler,
    pub(crate) camera_buffer: wgpu::Buffer,
    pub(crate) camera_bind_group: wgpu::BindGroup,
    pub(crate) texture_bind_group: wgpu::BindGroup,
    pub(crate) texture_array: wgpu::Texture,
    pub(crate) skin_preview: Option<egui::TextureHandle>,

    pub(crate) chunk_vbuf: Option<wgpu::Buffer>,
    pub(crate) chunk_ibuf: Option<wgpu::Buffer>,
    pub(crate) chunk_index_count: u32,
    pub(crate) chunk_vcap: u64,
    pub(crate) chunk_icap: u64,
    pub(crate) water_vbuf: Option<wgpu::Buffer>,
    pub(crate) water_ibuf: Option<wgpu::Buffer>,
    pub(crate) water_index_count: u32,
    pub(crate) water_vcap: u64,
    pub(crate) water_icap: u64,
}

impl Renderer {
    pub(crate) fn create_depth_texture(
        device: &wgpu::Device,
        width: u32,
        height: u32,
        format: wgpu::TextureFormat,
    ) -> (wgpu::Texture, wgpu::TextureView) {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("depth"),
            size: wgpu::Extent3d {
                width: width.max(1),
                height: height.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        (texture, view)
    }

    pub fn request_redraw(&self) {
        self.window.request_redraw();
    }

    pub fn resize(&mut self, new_size: PhysicalSize<u32>) {
        if new_size.width > 0 && new_size.height > 0 {
            self.config.width = new_size.width;
            self.config.height = new_size.height;
            self.surface.configure(&self.device, &self.config);
            self.recreate_scene_targets();
        }
    }

    pub fn set_resolution_scale(&mut self, scale: f32) {
        let scale = scale.clamp(0.5, 1.0);
        if (scale - self.render_scale).abs() > 0.001 {
            self.render_scale = scale;
            self.recreate_scene_targets();
        }
    }

    fn recreate_scene_targets(&mut self) {
        self.scene_width = ((self.config.width as f32 * self.render_scale).round() as u32).max(1);
        self.scene_height = ((self.config.height as f32 * self.render_scale).round() as u32).max(1);
        self.scene_texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("scaled scene color"),
            size: wgpu::Extent3d {
                width: self.scene_width,
                height: self.scene_height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.config.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        self.scene_view = self
            .scene_texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        self.upscale_bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("scaled scene bind group"),
            layout: &self.upscale_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&self.scene_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.upscale_sampler),
                },
            ],
        });
        let (depth, depth_view) = Self::create_depth_texture(
            &self.device,
            self.scene_width,
            self.scene_height,
            self.depth_format,
        );
        self.depth_texture = depth;
        self.depth_view = depth_view;
    }

    pub fn set_vsync(&mut self, enabled: bool) {
        let mode = if enabled {
            wgpu::PresentMode::AutoVsync
        } else {
            wgpu::PresentMode::AutoNoVsync
        };
        if self.config.present_mode != mode {
            self.config.present_mode = mode;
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

    pub fn set_paused(&self, paused: bool) {
        if paused {
            if let Err(e) = self.window.set_cursor_grab(CursorGrabMode::None) {
                tracing::warn!("cursor grab None failed: {e}");
            }
            self.window.set_cursor_visible(true);
        } else {
            if let Err(e) = self.window.set_cursor_grab(CursorGrabMode::Locked) {
                tracing::warn!("cursor grab Locked failed: {e}");
            }
            self.window.set_cursor_visible(false);
        }
    }

    pub fn set_target_block(&mut self, block: Option<glam::IVec3>) {
        let Some(block) = block else {
            self.outline_vertex_count = 0;
            return;
        };
        let x0 = block.x as f32 - 0.002;
        let y0 = block.y as f32 - 0.002;
        let z0 = block.z as f32 - 0.002;
        let x1 = block.x as f32 + 1.002;
        let y1 = block.y as f32 + 1.002;
        let z1 = block.z as f32 + 1.002;
        let corners = [
            [x0, y0, z0],
            [x1, y0, z0],
            [x1, y0, z1],
            [x0, y0, z1],
            [x0, y1, z0],
            [x1, y1, z0],
            [x1, y1, z1],
            [x0, y1, z1],
        ];
        let edges = [
            0usize, 1, 1, 2, 2, 3, 3, 0, 4, 5, 5, 6, 6, 7, 7, 4, 0, 4, 1, 5, 2, 6, 3, 7,
        ];
        let verts: Vec<[f32; 3]> = edges.iter().map(|&i| corners[i]).collect();
        self.queue
            .write_buffer(&self.outline_buffer, 0, bytemuck::cast_slice(&verts));
        self.outline_vertex_count = verts.len() as u32;
    }
}
