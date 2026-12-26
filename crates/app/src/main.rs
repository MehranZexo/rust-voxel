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

use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

use engine::renderer::Renderer;

struct App {
    renderer: Option<Renderer>,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.renderer.is_none() {
            let attrs = Window::default_attributes()
                .with_title("Rust Voxel")
                .with_inner_size(LogicalSize::new(1280.0, 720.0));

            let window = Arc::new(event_loop.create_window(attrs).expect("create window"));
            tracing::info!("window created");

            let renderer = pollster::block_on(Renderer::new(window));
            self.renderer = Some(renderer);
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        // Close is always handled, regardless of egui.
        if matches!(event, WindowEvent::CloseRequested) {
            tracing::info!("close requested");
            if let Some(r) = &self.renderer {
                r.wait_idle();
            }
            event_loop.exit();
            return;
        }

        // Let egui consume the event first (e.g. text fields, focused widgets).
        let consumed = self
            .renderer
            .as_mut()
            .map(|r| r.on_window_event(&event))
            .unwrap_or(false);
        if consumed {
            return;
        }

        match event {
            WindowEvent::Resized(size) => {
                if let Some(r) = &mut self.renderer {
                    r.resize(size);
                }
            }
            WindowEvent::RedrawRequested => {
                if let Some(r) = &mut self.renderer {
                    r.render();
                }
            }
            _ => {}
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
    let mut app = App { renderer: None };
    event_loop.run_app(&mut app).expect("run event loop");
}
