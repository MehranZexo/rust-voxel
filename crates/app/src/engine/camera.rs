use glam::{Mat4, Vec3};

pub struct Camera {
    pub position: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub aspect: f32,
    pub fovy: f32,
    pub znear: f32,
    pub zfar: f32,
}

pub struct FrustumPlane {
    pub normal: Vec3,
    pub d: f32,
}

impl Camera {
    pub fn new(aspect: f32) -> Self {
        Self {
            position: Vec3::new(7.5, 22.0, 30.0),
            yaw: -std::f32::consts::FRAC_PI_2,
            pitch: -0.5,
            aspect,
            fovy: 70f32.to_radians(),
            znear: 0.1,
            zfar: 300.0,
        }
    }

    pub fn forward(&self) -> Vec3 {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        Vec3::new(cy * cp, sp, sy * cp)
    }

    pub fn forward_flat(&self) -> Vec3 {
        let (sy, cy) = self.yaw.sin_cos();
        Vec3::new(cy, 0.0, sy).normalize_or_zero()
    }

    pub fn right_flat(&self) -> Vec3 {
        let (sy, cy) = self.yaw.sin_cos();
        Vec3::new(-sy, 0.0, cy).normalize_or_zero()
    }

    pub fn view_proj(&self) -> Mat4 {
        let target = self.position + self.forward();
        let view = Mat4::look_at_rh(self.position, target, Vec3::Y);
        let proj = Mat4::perspective_rh(self.fovy, self.aspect, self.znear, self.zfar);
        proj * view
    }

    pub fn frustum_planes(&self) -> [FrustumPlane; 6] {
        let vp = self.view_proj();

        // استخراج سطرها از ماتریس column-major
        let rows = [
            glam::Vec4::new(vp.col(0).x, vp.col(1).x, vp.col(2).x, vp.col(3).x),
            glam::Vec4::new(vp.col(0).y, vp.col(1).y, vp.col(2).y, vp.col(3).y),
            glam::Vec4::new(vp.col(0).z, vp.col(1).z, vp.col(2).z, vp.col(3).z),
            glam::Vec4::new(vp.col(0).w, vp.col(1).w, vp.col(2).w, vp.col(3).w),
        ];

        // فرمول استاندارد: plane = row3 ± rowX
        let extract = |a: glam::Vec4, b: glam::Vec4| -> FrustumPlane {
            let plane = a + b;
            let n = glam::Vec3::new(plane.x, plane.y, plane.z);
            let len = n.length();
            FrustumPlane {
                normal: n / len,
                d: plane.w / len,
            }
        };

        [
            extract(rows[3], rows[0]),  // left
            extract(rows[3], -rows[0]), // right
            extract(rows[3], rows[1]),  // bottom
            extract(rows[3], -rows[1]), // top
            extract(rows[3], rows[2]),  // near
            extract(rows[3], -rows[2]), // far
        ]
    }
}
