use super::EntitySystem;
use crate::world::block::Block;
use glam::Vec3;

#[derive(Clone, Copy)]
pub struct EntitySnapshot {
    pub id: u32,
    pub position: Vec3,
    pub yaw: f32,
    pub state: u8,
}

impl EntitySystem {
    pub fn set_network_client(&mut self, enabled: bool) {
        self.network_client = enabled;
        self.network_states.clear();
    }

    pub fn apply_network_state(&mut self, snapshot: EntitySnapshot) {
        if self.network_client {
            self.network_states.insert(snapshot.id, snapshot);
        }
    }

    pub fn network_snapshots(&self) -> Vec<EntitySnapshot> {
        self.animals
            .iter()
            .map(|animal| EntitySnapshot {
                id: animal.id,
                position: animal.pos,
                yaw: animal.yaw,
                state: animal.coat as u8,
            })
            .collect()
    }

    pub(super) fn apply_network_targets(&mut self, player: Vec3, dt: f32, max_distance: f32) {
        self.network_states.retain(|_, state| {
            (state.position.x - player.x).abs() < max_distance
                && (state.position.z - player.z).abs() < max_distance
        });
        for animal in &mut self.animals {
            if let Some(state) = self.network_states.get(&animal.id) {
                let blend = (dt * 12.0).clamp(0.0, 1.0);
                animal.pos = animal.pos.lerp(state.position, blend);
                let delta = (state.yaw - animal.yaw + std::f32::consts::PI)
                    .rem_euclid(std::f32::consts::TAU)
                    - std::f32::consts::PI;
                animal.yaw += delta * blend;
                animal.coat = match state.state {
                    4 => Block::Sand,
                    9 => Block::Sandstone,
                    _ => Block::Snow,
                };
            }
        }
    }
}
