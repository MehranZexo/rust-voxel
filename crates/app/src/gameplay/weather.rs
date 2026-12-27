use crate::gameplay::models::append_box;
use crate::world::block::Block;
use crate::world::mesh::BlockVertex;
use glam::Vec3;

#[derive(Clone, Copy)]
struct Particle {
    position: Vec3,
    drift: f32,
}

/// Lightweight deterministic precipitation rendered as tiny voxel particles.
pub struct WeatherSystem {
    particles: Vec<Particle>,
    timer: f32,
    weather: Weather,
    seed: u64,
    sequence: u64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Weather {
    Clear,
    Rain,
    Snow,
}

impl WeatherSystem {
    pub fn new(seed: u32) -> Self {
        Self {
            particles: Vec::with_capacity(96),
            timer: 0.0,
            weather: Weather::Clear,
            seed: seed as u64,
            sequence: 0,
        }
    }

    pub fn reset(&mut self, seed: u32) {
        self.particles.clear();
        self.timer = 0.0;
        self.weather = Weather::Clear;
        self.seed = seed as u64;
        self.sequence = 0;
    }

    pub fn update(&mut self, center: Vec3, dt: f32) {
        self.timer += dt;
        if self.timer >= 75.0 {
            self.timer %= 75.0;
            self.sequence = self.sequence.wrapping_add(1);
            self.weather = match mix(self.seed ^ self.sequence) % 5 {
                0 => Weather::Rain,
                1 => Weather::Snow,
                _ => Weather::Clear,
            };
            if self.weather == Weather::Clear {
                self.particles.clear();
            }
        }
        if self.weather == Weather::Clear {
            return;
        }

        let desired = if self.weather == Weather::Rain {
            72
        } else {
            48
        };
        while self.particles.len() < desired {
            let id = self
                .sequence
                .wrapping_mul(131)
                .wrapping_add(self.particles.len() as u64);
            let a = mix(self.seed ^ id);
            let b = mix(a ^ 0x9e37_79b9);
            self.particles.push(Particle {
                position: center
                    + Vec3::new(
                        (a as u32 as f32 / u32::MAX as f32 - 0.5) * 28.0,
                        4.0 + (b as u32 as f32 / u32::MAX as f32) * 12.0,
                        ((a >> 32) as u32 as f32 / u32::MAX as f32 - 0.5) * 28.0,
                    ),
                drift: ((b >> 32) as u32 as f32 / u32::MAX as f32 - 0.5) * 1.8,
            });
        }

        let fall_speed = if self.weather == Weather::Rain {
            11.0
        } else {
            2.0
        };
        for (index, particle) in self.particles.iter_mut().enumerate() {
            particle.position.y -= fall_speed * dt;
            particle.position.x += particle.drift * dt;
            let dx = particle.position.x - center.x;
            let dz = particle.position.z - center.z;
            if particle.position.y < center.y - 3.0 || dx * dx + dz * dz > 400.0 {
                let id = self.sequence.wrapping_mul(977).wrapping_add(index as u64);
                let a = mix(self.seed ^ id);
                let b = mix(a ^ 0x85eb_ca6b);
                particle.position = center
                    + Vec3::new(
                        (a as u32 as f32 / u32::MAX as f32 - 0.5) * 28.0,
                        10.0 + (b as u32 as f32 / u32::MAX as f32) * 7.0,
                        ((a >> 32) as u32 as f32 / u32::MAX as f32 - 0.5) * 28.0,
                    );
                particle.drift = ((b >> 32) as u32 as f32 / u32::MAX as f32 - 0.5) * 1.8;
            }
        }
    }

    pub fn mesh(&self) -> (Vec<BlockVertex>, Vec<u32>) {
        if self.weather == Weather::Clear {
            return (Vec::new(), Vec::new());
        }
        let mut vertices = Vec::with_capacity(self.particles.len() * 24);
        let mut indices = Vec::with_capacity(self.particles.len() * 36);
        for particle in &self.particles {
            let (size, block) = if self.weather == Weather::Rain {
                (Vec3::new(0.025, 0.24, 0.025), Block::Crystal)
            } else {
                (Vec3::splat(0.075), Block::Snow)
            };
            append_box(
                &mut vertices,
                &mut indices,
                particle.position - size,
                particle.position + size,
                block,
            );
        }
        (vertices, indices)
    }
}

fn mix(mut value: u64) -> u64 {
    value ^= value >> 30;
    value = value.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    value ^= value >> 27;
    value = value.wrapping_mul(0x94d0_49bb_1331_11eb);
    value ^ (value >> 31)
}
