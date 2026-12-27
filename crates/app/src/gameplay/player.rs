use crate::engine::camera::Camera;
use crate::world::block::{def, Block};
use crate::world::World;
use glam::Vec3;

pub const PLAYER_HALF_WIDTH: f32 = 0.3;
pub const PLAYER_HEIGHT: f32 = 1.8;
pub const EYE_HEIGHT: f32 = 1.62;

const GRAVITY: f32 = -25.0;
const JUMP_VEL: f32 = 8.5;
const WALK_SPEED: f32 = 5.0;
const RUN_SPEED: f32 = 8.0;
const MAX_FALL_SPEED: f32 = 50.0;

pub struct PlayerInput {
    pub forward: f32,
    pub right: f32,
    pub jump: bool,
    pub run: bool,
    pub crouch: bool,
}

impl Default for PlayerInput {
    fn default() -> Self {
        Self {
            forward: 0.0,
            right: 0.0,
            jump: false,
            run: false,
            crouch: false,
        }
    }
}

#[derive(Clone)]
pub struct PlayerController {
    pub pos: Vec3,
    pub vel: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub on_ground: bool,
    pub sensitivity: f32,
    pub crouching: bool,
    pub swimming: bool,
}

impl PlayerController {
    pub fn new() -> Self {
        Self {
            pos: Vec3::new(7.5, 20.0, 30.0),
            vel: Vec3::ZERO,
            yaw: -std::f32::consts::FRAC_PI_2,
            pitch: -0.3,
            on_ground: false,
            sensitivity: 0.0025,
            crouching: false,
            swimming: false,
        }
    }

    pub fn aabb(&self) -> (Vec3, Vec3) {
        let min = Vec3::new(
            self.pos.x - PLAYER_HALF_WIDTH,
            self.pos.y,
            self.pos.z - PLAYER_HALF_WIDTH,
        );
        let max = Vec3::new(
            self.pos.x + PLAYER_HALF_WIDTH,
            self.pos.y + if self.crouching { 1.2 } else { PLAYER_HEIGHT },
            self.pos.z + PLAYER_HALF_WIDTH,
        );
        (min, max)
    }

    pub fn eye_pos(&self) -> Vec3 {
        self.pos + Vec3::Y * if self.crouching { 1.08 } else { EYE_HEIGHT }
    }

    pub fn forward(&self) -> Vec3 {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        Vec3::new(cy * cp, sp, sy * cp)
    }

    pub fn apply_to_camera(&self, cam: &mut Camera) {
        cam.position = self.eye_pos();
        cam.yaw = self.yaw;
        cam.pitch = self.pitch;
    }

    pub fn mouse_look(&mut self, dx: f64, dy: f64) {
        self.yaw += dx as f32 * self.sensitivity;
        self.pitch -= dy as f32 * self.sensitivity;
        self.pitch = self.pitch.clamp(-1.5, 1.5);
    }

    pub fn reconcile_position(&mut self, authoritative: Vec3) {
        if !authoritative.is_finite() {
            return;
        }
        let error = authoritative - self.pos;
        let distance = error.length();
        if distance > 2.5 {
            self.pos = authoritative;
            self.vel = Vec3::ZERO;
        } else if distance > 0.025 {
            self.pos += error * 0.35;
        }
    }

    pub fn update(&mut self, world: &World, input: &PlayerInput, dt: f32) {
        self.crouching = input.crouch;
        if !input.crouch && self.aabb_hits_solid(world) {
            self.crouching = true;
        }
        self.swimming = self.touches_water(world);
        let (sy, cy) = self.yaw.sin_cos();
        let forward_h = Vec3::new(cy, 0.0, sy);
        let right_h = Vec3::new(-sy, 0.0, cy);

        let speed = if self.crouching {
            WALK_SPEED * 0.4
        } else if input.run {
            RUN_SPEED
        } else {
            WALK_SPEED
        };
        let target = forward_h * input.forward * speed + right_h * input.right * speed;

        self.vel.x = target.x;
        self.vel.z = target.z;

        if input.jump && (self.on_ground || self.swimming) {
            self.vel.y = if self.swimming { 3.0 } else { JUMP_VEL };
            self.on_ground = false;
        }

        if self.swimming {
            self.vel.y += 7.0 * dt;
            self.vel *= 0.88f32.powf(dt * 60.0);
            self.vel.x = target.x * 0.65;
            self.vel.z = target.z * 0.65;
        } else {
            self.vel.y += GRAVITY * dt;
        }
        if self.vel.y < -MAX_FALL_SPEED {
            self.vel.y = -MAX_FALL_SPEED;
        }

        self.move_axis(world, dt, 1);
        self.move_axis(world, dt, 0);
        self.move_axis(world, dt, 2);

        if self.pos.y < -10.0 {
            self.pos = Vec3::new(7.5, 20.0, 30.0);
            self.vel = Vec3::ZERO;
        }
    }

    fn touches_water(&self, world: &World) -> bool {
        let (min, max) = self.aabb();
        let x0 = min.x.floor() as i32;
        let x1 = (max.x - 1e-4).floor() as i32;
        let y0 = min.y.floor() as i32;
        let y1 = (max.y - 1e-4).floor() as i32;
        let z0 = min.z.floor() as i32;
        let z1 = (max.z - 1e-4).floor() as i32;
        for y in y0..=y1 {
            for z in z0..=z1 {
                for x in x0..=x1 {
                    if world.get_block(x, y, z) == Block::Water {
                        return true;
                    }
                }
            }
        }
        false
    }

    fn move_axis(&mut self, world: &World, dt: f32, axis: usize) {
        let delta = self.vel[axis] * dt;
        if delta.abs() < 1e-6 {
            return;
        }

        let old = self.pos;
        self.pos[axis] += delta;

        if self.aabb_hits_solid(world) {
            self.pos[axis] = old[axis];
            self.vel[axis] = 0.0;

            if axis == 1 && delta < 0.0 {
                self.on_ground = true;
            }
        } else if axis == 1 && delta < 0.0 {
            self.on_ground = false;
        }
    }

    fn aabb_hits_solid(&self, world: &World) -> bool {
        let (min, max) = self.aabb();
        let x0 = min.x.floor() as i32;
        let x1 = (max.x - 1e-4).floor() as i32;
        let y0 = min.y.floor() as i32;
        let y1 = (max.y - 1e-4).floor() as i32;
        let z0 = min.z.floor() as i32;
        let z1 = (max.z - 1e-4).floor() as i32;

        for y in y0..=y1 {
            for z in z0..=z1 {
                for x in x0..=x1 {
                    let b = world.get_block(x, y, z);
                    if b != Block::Air && def(b).solid {
                        return true;
                    }
                }
            }
        }
        false
    }
}
