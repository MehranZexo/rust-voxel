use crate::world::block::{def, Block};
use crate::world::World;
use glam::{IVec3, Vec3};

pub struct RayHit {
    pub pos: IVec3,
    pub normal: IVec3,
    pub distance: f32,
}

pub fn raycast(world: &World, origin: Vec3, dir: Vec3, max_dist: f32) -> Option<RayHit> {
    if dir.length_squared() < 1e-8 {
        return None;
    }
    let dir = dir.normalize();
    let step = IVec3::new(
        if dir.x >= 0.0 { 1 } else { -1 },
        if dir.y >= 0.0 { 1 } else { -1 },
        if dir.z >= 0.0 { 1 } else { -1 },
    );
    let t_delta = Vec3::new(
        if dir.x.abs() < 1e-6 {
            f32::INFINITY
        } else {
            1.0 / dir.x.abs()
        },
        if dir.y.abs() < 1e-6 {
            f32::INFINITY
        } else {
            1.0 / dir.y.abs()
        },
        if dir.z.abs() < 1e-6 {
            f32::INFINITY
        } else {
            1.0 / dir.z.abs()
        },
    );
    let mut voxel = IVec3::new(
        origin.x.floor() as i32,
        origin.y.floor() as i32,
        origin.z.floor() as i32,
    );
    let t_max_x = if dir.x > 1e-6 {
        (voxel.x as f32 + 1.0 - origin.x) / dir.x
    } else if dir.x < -1e-6 {
        (origin.x - voxel.x as f32) / -dir.x
    } else {
        f32::INFINITY
    };
    let t_max_y = if dir.y > 1e-6 {
        (voxel.y as f32 + 1.0 - origin.y) / dir.y
    } else if dir.y < -1e-6 {
        (origin.y - voxel.y as f32) / -dir.y
    } else {
        f32::INFINITY
    };
    let t_max_z = if dir.z > 1e-6 {
        (voxel.z as f32 + 1.0 - origin.z) / dir.z
    } else if dir.z < -1e-6 {
        (origin.z - voxel.z as f32) / -dir.z
    } else {
        f32::INFINITY
    };
    let mut t_max = Vec3::new(t_max_x, t_max_y, t_max_z);
    let mut last_axis = 0;
    for _ in 0..512 {
        let b = world.get_block(voxel.x, voxel.y, voxel.z);
        if b != Block::Air && def(b).solid {
            let normal = match last_axis {
                0 => IVec3::new(-step.x, 0, 0),
                1 => IVec3::new(0, -step.y, 0),
                _ => IVec3::new(0, 0, -step.z),
            };
            return Some(RayHit {
                pos: voxel,
                normal,
                distance: t_max.min_element(),
            });
        }
        if t_max.x < t_max.y && t_max.x < t_max.z {
            if t_max.x > max_dist {
                return None;
            }
            t_max.x += t_delta.x;
            voxel.x += step.x;
            last_axis = 0;
        } else if t_max.y < t_max.z {
            if t_max.y > max_dist {
                return None;
            }
            t_max.y += t_delta.y;
            voxel.y += step.y;
            last_axis = 1;
        } else {
            if t_max.z > max_dist {
                return None;
            }
            t_max.z += t_delta.z;
            voxel.z += step.z;
            last_axis = 2;
        }
    }
    None
}
