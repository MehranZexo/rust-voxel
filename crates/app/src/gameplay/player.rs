// stub
use crate::engine::camera::Camera;
use glam::Vec3;

pub struct PlayerController {
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub speed: f32,
    pub sensitivity: f32,
}

impl PlayerController {
    pub fn new() -> Self {
        Self {
            pos: Vec3::new(7.5, 22.0, 30.0),
            yaw: -std::f32::consts::FRAC_PI_2,
            pitch: -0.5,
            speed: 15.0,
            sensitivity: 0.0025,
        }
    }

    pub fn apply_to_camera(&self, cam: &mut Camera) {
        cam.position = self.pos;
        cam.yaw = self.yaw;
        cam.pitch = self.pitch;
    }

    pub fn mouse_look(&mut self, dx: f64, dy: f64) {
        self.yaw += dx as f32 * self.sensitivity;
        self.pitch -= dy as f32 * self.sensitivity;
        self.pitch = self.pitch.clamp(-1.5, 1.5);
    }

    pub fn update(&mut self, forward: f32, right: f32, up: f32, dt: f32) {
        let (sy, cy) = self.yaw.sin_cos();
        let f = Vec3::new(cy, 0.0, sy);
        let r = Vec3::new(-sy, 0.0, cy);

        let mut vel = Vec3::ZERO;
        vel += f * forward;
        vel += r * right;
        vel += Vec3::Y * up;

        if vel.length_squared() > 0.0 {
            vel = vel.normalize() * self.speed;
        }

        self.pos += vel * dt;
    }
}
