#![allow(dead_code)]

mod app;
mod app_actions;
mod app_simulation;
mod engine;
mod gameplay;
mod stubs;
mod texture_gen;
mod ui;
mod world;

use app::App;
use winit::event_loop::EventLoop;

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
