use crate::engine::camera::FrustumPlane;
use glam::Vec3;

pub fn aabb_intersects_frustum(min: Vec3, max: Vec3, planes: &[FrustumPlane; 6]) -> bool {
    for plane in planes {
        let px = if plane.normal.x > 0.0 { max.x } else { min.x };
        let py = if plane.normal.y > 0.0 { max.y } else { min.y };
        let pz = if plane.normal.z > 0.0 { max.z } else { min.z };
        let p = Vec3::new(px, py, pz);
        if plane.normal.dot(p) + plane.d < 0.0 {
            return false;
        }
    }
    true
}
