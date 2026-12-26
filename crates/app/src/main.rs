#![allow(dead_code)]

mod ecs;
mod engine;
mod entities;
mod gameplay;
mod mesh_gen;
mod network;
mod persistence;
mod settings;
mod sound_gen;
mod texture_gen;
mod ui;
mod voice;
mod world;

use std::collections::HashSet;
use std::sync::Arc;
use std::time::Instant;

use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{DeviceEvent, ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{CursorGrabMode, Window, WindowId};

use engine::camera::Camera;
use engine::renderer::Renderer;
use gameplay::player::PlayerController;
use world::{generation, meshing};

struct App {
    renderer: Option<Renderer>,
    player: PlayerController,
    keys: HashSet<KeyCode>,
    last_time: Instant,
    world_built: bool,
}

impl App {
    fn new() -> Self {
        Self {
            renderer: None,
            player: PlayerController::new(),
            keys: HashSet::new(),
            last_time: Instant::now(),
            world_built: false,
        }
    }

    fn build_world(&mut self) {
        let seed = 1337u32;
        let mut all_verts = Vec::new();
        let mut all_idxs = Vec::new();

        for cz in -1..=1 {
            for cx in -1..=1 {
                let chunk = generation::generate_chunk(cx, cz, seed);
                let (verts, idxs) = meshing::mesh_chunk(&chunk);
                let base = all_verts.len() as u32;

                let ox = (cx * 16) as f32;
                let oz = (cz * 16) as f32;

                for mut v in verts {
                    v.pos[0] += ox;
                    v.pos[2] += oz;
                    all_verts.push(v);
                }
                for i in idxs {
                    all_idxs.push(i + base);
                }
            }
        }

        tracing::info!(
            "world built: {} verts, {} tris",
            all_verts.len(),
            all_idxs.len() / 3
        );

        if let Some(r) = &mut self.renderer {
            r.upload_chunks(&all_verts, &all_idxs);
        }
        self.world_built = true;
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.renderer.is_none() {
            let attrs = Window::default_attributes()
                .with_title("Rust Voxel")
                .with_inner_size(LogicalSize::new(1280.0, 720.0));

            let window = Arc::new(event_loop.create_window(attrs).expect("create window"));
            tracing::info!("window created");

            let _ = window.set_cursor_grab(CursorGrabMode::Locked);
            window.set_cursor_visible(false);

            let renderer = pollster::block_on(Renderer::new(window));
            self.renderer = Some(renderer);

            if !self.world_built {
                self.build_world();
            }

            self.last_time = Instant::now();
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        if matches!(event, WindowEvent::CloseRequested) {
            tracing::info!("close requested");
            if let Some(r) = &self.renderer {
                r.wait_idle();
            }
            event_loop.exit();
            return;
        }

        // handle input BEFORE egui for camera keys
        match &event {
            WindowEvent::KeyboardInput { event: key_ev, .. } => {
                if let PhysicalKey::Code(code) = key_ev.physical_key {
                    match key_ev.state {
                        ElementState::Pressed => {
                            self.keys.insert(code);
                        }
                        ElementState::Released => {
                            self.keys.remove(&code);
                        }
                    }
                }
            }
            WindowEvent::Focused(false) => {
                self.keys.clear();
            }
            WindowEvent::Resized(size) => {
                if let Some(r) = &mut self.renderer {
                    r.resize(*size);
                }
            }
            WindowEvent::RedrawRequested => {
                // update player
                let now = Instant::now();
                let dt = now.duration_since(self.last_time).as_secs_f32().min(0.1);
                self.last_time = now;

                let fwd = if self.keys.contains(&KeyCode::KeyW) {
                    1.0
                } else {
                    0.0
                } - if self.keys.contains(&KeyCode::KeyS) {
                    1.0
                } else {
                    0.0
                };
                let rgt = if self.keys.contains(&KeyCode::KeyD) {
                    1.0
                } else {
                    0.0
                } - if self.keys.contains(&KeyCode::KeyA) {
                    1.0
                } else {
                    0.0
                };
                let up = if self.keys.contains(&KeyCode::Space) {
                    1.0
                } else {
                    0.0
                } - if self.keys.contains(&KeyCode::ShiftLeft) {
                    1.0
                } else {
                    0.0
                };

                self.player.update(fwd, rgt, up, dt);

                if let Some(r) = &mut self.renderer {
                    let aspect = r.aspect();
                    let mut cam = Camera::new(aspect);
                    self.player.apply_to_camera(&mut cam);
                    r.render(&cam);
                }
            }
            _ => {}
        }

        // let egui consume event
        if let Some(r) = &mut self.renderer {
            let _ = r.on_window_event(&event);
        }
    }

    fn device_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _device_id: winit::event::DeviceId,
        event: DeviceEvent,
    ) {
        if let DeviceEvent::MouseMotion { delta } = event {
            self.player.mouse_look(delta.0, delta.1);
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(r) = &self.renderer {
            r.request_redraw();
        }
    }
}

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
                tracing_subscriber::EnvFilter::new(
                    "info,wgpu=error,wgpu_core=error,wgpu_hal=error,naga=error",
                )
            }),
        )
        .init();

    tracing::info!("starting rust-voxel");

    let event_loop = EventLoop::new().expect("create event loop");
    let mut app = App::new();
    event_loop.run_app(&mut app).expect("run event loop");
}
