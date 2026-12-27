use crate::gameplay::models::{append_box, append_humanoid, rotate_vertices};
use crate::gameplay::player::PlayerController;
use crate::world::block::{def, Block};
use crate::world::chunk::CHUNK_SIZE;
use crate::world::mesh::BlockVertex;
use crate::world::World;
use glam::Vec3;
use std::collections::{HashMap, HashSet};

mod entity_network;
pub use entity_network::EntitySnapshot;

struct Animal {
    id: u32,
    pos: Vec3,
    vel: Vec3,
    yaw: f32,
    target_yaw: f32,
    turn_timer: f32,
    phase: f32,
    coat: Block,
}

pub struct EntitySystem {
    animals: Vec<Animal>,
    spawned_chunks: HashSet<(i32, i32)>,
    animation_time: f32,
    network_client: bool,
    network_states: HashMap<u32, EntitySnapshot>,
}

impl EntitySystem {
    pub fn new() -> Self {
        Self {
            animals: Vec::new(),
            spawned_chunks: HashSet::new(),
            animation_time: 0.0,
            network_client: false,
            network_states: HashMap::new(),
        }
    }

    pub fn on_chunk_generated(&mut self, world: &World, cx: i32, cz: i32, seed: u32) {
        if !self.spawned_chunks.insert((cx, cz)) {
            return;
        }
        let hash = (seed as u64)
            .wrapping_add((cx as i64 as u64).wrapping_mul(0x9e37_79b9))
            .rotate_left(13)
            ^ (cz as i64 as u64).wrapping_mul(0x85eb_ca6b);
        if hash % 3 != 0 {
            return;
        }
        let lx = (hash as usize) % CHUNK_SIZE;
        let lz = ((hash >> 8) as usize) % CHUNK_SIZE;
        let wx = cx * CHUNK_SIZE as i32 + lx as i32;
        let wz = cz * CHUNK_SIZE as i32 + lz as i32;
        for y in (0..CHUNK_SIZE as i32).rev() {
            let block = world.get_block(wx, y, wz);
            let walkable_surface = matches!(
                block,
                Block::Grass
                    | Block::Dirt
                    | Block::Sand
                    | Block::Sandstone
                    | Block::Snow
                    | Block::Stone
            ) && world.get_block(wx, y + 1, wz) == Block::Air;
            if walkable_surface {
                let variation = ((hash >> 16) as f32 / u32::MAX as f32) * std::f32::consts::TAU;
                self.animals.push(Animal {
                    id: hash as u32,
                    pos: Vec3::new(wx as f32 + 0.5, y as f32 + 1.0, wz as f32 + 0.5),
                    vel: Vec3::ZERO,
                    yaw: variation,
                    target_yaw: variation,
                    turn_timer: 0.4 + (hash as u32 as f32 / u32::MAX as f32) * 1.5,
                    phase: variation,
                    coat: match block {
                        Block::Snow => Block::Snow,
                        Block::Sand => Block::Sandstone,
                        _ => Block::Sand,
                    },
                });
                break;
            }
        }
    }

    pub fn update(&mut self, world: &World, player: Vec3, dt: f32, render_distance: i32) {
        self.animation_time += dt;
        let max_distance = (render_distance + 3) as f32 * CHUNK_SIZE as f32;
        self.animals.retain(|animal| {
            (animal.pos.x - player.x).abs() < max_distance
                && (animal.pos.z - player.z).abs() < max_distance
        });
        if self.network_client {
            self.apply_network_targets(player, dt, max_distance);
            return;
        }
        for animal in &mut self.animals {
            animal.phase += dt;
            animal.turn_timer -= dt;
            let away = animal.pos - player;
            let horizontal = Vec3::new(away.x, 0.0, away.z);
            let fleeing = horizontal.length_squared() < 64.0 && horizontal.length_squared() > 0.01;
            if fleeing {
                animal.target_yaw = horizontal.x.atan2(horizontal.z);
            } else if animal.turn_timer <= 0.0 {
                animal.target_yaw += animal.phase.sin() * 1.2;
                animal.turn_timer = 1.1 + animal.phase.cos().abs() * 2.0;
            }
            let turn = (animal.target_yaw - animal.yaw + std::f32::consts::PI)
                .rem_euclid(std::f32::consts::TAU)
                - std::f32::consts::PI;
            animal.yaw += turn.clamp(-dt * 3.2, dt * 3.2);
            let forward = Vec3::new(animal.yaw.sin(), 0.0, animal.yaw.cos());
            let speed = if fleeing {
                2.4
            } else if animal.turn_timer > 1.1 {
                0.8
            } else {
                0.12
            };
            animal.vel.x = forward.x * speed;
            animal.vel.z = forward.z * speed;
            animal.vel.y = (animal.vel.y - 22.0 * dt).max(-40.0);
            for axis in [1, 0, 2] {
                let old = animal.pos[axis];
                animal.pos[axis] += animal.vel[axis] * dt;
                if animal_hits(world, animal.pos) {
                    animal.pos[axis] = old;
                    animal.vel[axis] = 0.0;
                    if axis != 1 {
                        animal.yaw += std::f32::consts::PI * 0.7;
                    }
                }
            }
        }
    }

    pub fn mesh(
        &self,
        player: &PlayerController,
        third_person: bool,
        remote_players: &[(Vec3, f32)],
    ) -> (Vec<BlockVertex>, Vec<u32>) {
        let mut verts = Vec::new();
        let mut idxs = Vec::new();
        for animal in &self.animals {
            let first_vertex = verts.len();
            let base = animal.pos;
            let swing = animal.phase.sin() * 0.12;
            append_box(
                &mut verts,
                &mut idxs,
                base + Vec3::new(-0.34, 0.62, -0.52),
                base + Vec3::new(0.34, 1.12, 0.35),
                animal.coat,
            );
            append_box(
                &mut verts,
                &mut idxs,
                base + Vec3::new(-0.22, 0.86, 0.25),
                base + Vec3::new(0.22, 1.35, 0.64),
                animal.coat,
            );
            append_box(
                &mut verts,
                &mut idxs,
                base + Vec3::new(-0.08, 0.46 + swing, -0.42),
                base + Vec3::new(0.08, 0.94 + swing, -0.25),
                Block::Wood,
            );
            append_box(
                &mut verts,
                &mut idxs,
                base + Vec3::new(0.19, 0.46 - swing, -0.42),
                base + Vec3::new(0.31, 0.94 - swing, -0.25),
                Block::Wood,
            );
            append_box(
                &mut verts,
                &mut idxs,
                base + Vec3::new(-0.08, 0.46 - swing, 0.18),
                base + Vec3::new(0.08, 0.94 - swing, 0.34),
                Block::Wood,
            );
            append_box(
                &mut verts,
                &mut idxs,
                base + Vec3::new(0.19, 0.46 + swing, 0.18),
                base + Vec3::new(0.31, 0.94 + swing, 0.34),
                Block::Wood,
            );
            for (x, z, leg_swing) in [
                (-0.08, -0.32, swing),
                (0.19, -0.32, -swing),
                (-0.08, 0.27, -swing),
                (0.19, 0.27, swing),
            ] {
                append_box(
                    &mut verts,
                    &mut idxs,
                    base + Vec3::new(x, 0.38 + leg_swing, z),
                    base + Vec3::new(x + 0.12, 0.53 + leg_swing, z + 0.12),
                    Block::Stone,
                );
            }
            // A small bright eye and ears make the procedural quadruped read clearly.
            append_box(
                &mut verts,
                &mut idxs,
                base + Vec3::new(-0.225, 1.18, 0.48),
                base + Vec3::new(-0.19, 1.23, 0.53),
                Block::Crystal,
            );
            append_box(
                &mut verts,
                &mut idxs,
                base + Vec3::new(0.19, 1.18, 0.48),
                base + Vec3::new(0.225, 1.23, 0.53),
                Block::Crystal,
            );
            append_box(
                &mut verts,
                &mut idxs,
                base + Vec3::new(-0.17, 1.28, 0.32),
                base + Vec3::new(-0.10, 1.48, 0.38),
                Block::Wood,
            );
            append_box(
                &mut verts,
                &mut idxs,
                base + Vec3::new(0.10, 1.28, 0.32),
                base + Vec3::new(0.17, 1.48, 0.38),
                Block::Wood,
            );
            rotate_vertices(&mut verts[first_vertex..], base, animal.yaw);
        }
        if third_person {
            append_humanoid(
                &mut verts,
                &mut idxs,
                player.pos,
                player.yaw,
                player.vel.length(),
                self.animation_time,
            );
        }
        for (position, yaw) in remote_players {
            append_humanoid(
                &mut verts,
                &mut idxs,
                *position,
                *yaw,
                0.8,
                self.animation_time,
            );
        }
        (verts, idxs)
    }
}

fn animal_hits(world: &World, pos: Vec3) -> bool {
    let min = pos + Vec3::new(-0.3, 0.0, -0.3);
    let max = pos + Vec3::new(0.3, 1.1, 0.3);
    for y in min.y.floor() as i32..=(max.y - 1e-4).floor() as i32 {
        for z in min.z.floor() as i32..=(max.z - 1e-4).floor() as i32 {
            for x in min.x.floor() as i32..=(max.x - 1e-4).floor() as i32 {
                let block = world.get_block(x, y, z);
                if block != Block::Air && def(block).solid {
                    return true;
                }
            }
        }
    }
    false
}
