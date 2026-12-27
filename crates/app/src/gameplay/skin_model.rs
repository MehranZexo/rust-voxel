use crate::gameplay::models::rotate_vertices;
use crate::world::mesh::BlockVertex;
use glam::Vec3;

const SCALE: f32 = 0.05625;
const SKIN_LAYER: u32 = crate::world::block::TILE_COUNT;

pub(crate) fn append_humanoid(
    verts: &mut Vec<BlockVertex>,
    idxs: &mut Vec<u32>,
    origin: Vec3,
    yaw: f32,
    speed: f32,
    time: f32,
) {
    let first_vertex = verts.len();
    let amount = (speed / 8.0).clamp(0.0, 1.0);
    let swing = (time * (8.0 + speed.min(8.0))).sin() * amount * 0.12;
    let head = [
        rect(0.0, 8.0, 8.0, 8.0),
        rect(16.0, 8.0, 8.0, 8.0),
        rect(8.0, 0.0, 8.0, 8.0),
        rect(16.0, 0.0, 8.0, 8.0),
        rect(8.0, 8.0, 8.0, 8.0),
        rect(24.0, 8.0, 8.0, 8.0),
    ];
    let body = [
        rect(16.0, 20.0, 4.0, 12.0),
        rect(28.0, 20.0, 4.0, 12.0),
        rect(20.0, 16.0, 8.0, 4.0),
        rect(28.0, 16.0, 8.0, 4.0),
        rect(20.0, 20.0, 8.0, 12.0),
        rect(32.0, 20.0, 8.0, 12.0),
    ];
    let right_arm = [
        rect(40.0, 20.0, 4.0, 12.0),
        rect(48.0, 20.0, 4.0, 12.0),
        rect(44.0, 16.0, 4.0, 4.0),
        rect(48.0, 16.0, 4.0, 4.0),
        rect(44.0, 20.0, 4.0, 12.0),
        rect(52.0, 20.0, 4.0, 12.0),
    ];
    let left_arm = [
        rect(32.0, 52.0, 4.0, 12.0),
        rect(40.0, 52.0, 4.0, 12.0),
        rect(36.0, 48.0, 4.0, 4.0),
        rect(40.0, 48.0, 4.0, 4.0),
        rect(36.0, 52.0, 4.0, 12.0),
        rect(44.0, 52.0, 4.0, 12.0),
    ];
    let right_leg = [
        rect(0.0, 20.0, 4.0, 12.0),
        rect(8.0, 20.0, 4.0, 12.0),
        rect(4.0, 16.0, 4.0, 4.0),
        rect(8.0, 16.0, 4.0, 4.0),
        rect(4.0, 20.0, 4.0, 12.0),
        rect(12.0, 20.0, 4.0, 12.0),
    ];
    let left_leg = [
        rect(16.0, 52.0, 4.0, 12.0),
        rect(24.0, 52.0, 4.0, 12.0),
        rect(20.0, 48.0, 4.0, 4.0),
        rect(24.0, 48.0, 4.0, 4.0),
        rect(20.0, 52.0, 4.0, 12.0),
        rect(28.0, 52.0, 4.0, 12.0),
    ];

    append_box(
        verts,
        idxs,
        origin + Vec3::new(-4.0, 12.0, -2.0) * SCALE,
        origin + Vec3::new(4.0, 24.0, 2.0) * SCALE,
        &body,
    );
    append_box(
        verts,
        idxs,
        origin + Vec3::new(-4.0, 24.0, -4.0) * SCALE,
        origin + Vec3::new(4.0, 32.0, 4.0) * SCALE,
        &head,
    );
    append_box(
        verts,
        idxs,
        origin + Vec3::new(-8.0, 12.0 + swing * 10.0, -2.0) * SCALE,
        origin + Vec3::new(-4.0, 24.0 + swing * 10.0, 2.0) * SCALE,
        &right_arm,
    );
    append_box(
        verts,
        idxs,
        origin + Vec3::new(4.0, 12.0 - swing * 10.0, -2.0) * SCALE,
        origin + Vec3::new(8.0, 24.0 - swing * 10.0, 2.0) * SCALE,
        &left_arm,
    );
    append_box(
        verts,
        idxs,
        origin + Vec3::new(-4.0, 0.0 + swing * 10.0, -2.0) * SCALE,
        origin + Vec3::new(0.0, 12.0 + swing * 10.0, 2.0) * SCALE,
        &right_leg,
    );
    append_box(
        verts,
        idxs,
        origin + Vec3::new(0.0, 0.0 - swing * 10.0, -2.0) * SCALE,
        origin + Vec3::new(4.0, 12.0 - swing * 10.0, 2.0) * SCALE,
        &left_leg,
    );
    rotate_vertices(&mut verts[first_vertex..], origin, yaw);
}

fn rect(x: f32, y: f32, width: f32, height: f32) -> [f32; 4] {
    [x / 64.0, y / 64.0, (x + width) / 64.0, (y + height) / 64.0]
}

fn append_box(
    verts: &mut Vec<BlockVertex>,
    idxs: &mut Vec<u32>,
    min: Vec3,
    max: Vec3,
    face_uv: &[[f32; 4]; 6],
) {
    let faces = [
        (
            Vec3::X,
            [
                [max.x, min.y, min.z],
                [max.x, max.y, min.z],
                [max.x, max.y, max.z],
                [max.x, min.y, max.z],
            ],
        ),
        (
            -Vec3::X,
            [
                [min.x, min.y, max.z],
                [min.x, max.y, max.z],
                [min.x, max.y, min.z],
                [min.x, min.y, min.z],
            ],
        ),
        (
            Vec3::Y,
            [
                [min.x, max.y, min.z],
                [min.x, max.y, max.z],
                [max.x, max.y, max.z],
                [max.x, max.y, min.z],
            ],
        ),
        (
            -Vec3::Y,
            [
                [min.x, min.y, max.z],
                [min.x, min.y, min.z],
                [max.x, min.y, min.z],
                [max.x, min.y, max.z],
            ],
        ),
        (
            Vec3::Z,
            [
                [max.x, min.y, max.z],
                [max.x, max.y, max.z],
                [min.x, max.y, max.z],
                [min.x, min.y, max.z],
            ],
        ),
        (
            -Vec3::Z,
            [
                [min.x, min.y, min.z],
                [min.x, max.y, min.z],
                [max.x, max.y, min.z],
                [max.x, min.y, min.z],
            ],
        ),
    ];
    for (face, (normal, points)) in faces.into_iter().enumerate() {
        let [u0, v0, u1, v1] = face_uv[face];
        let uv = match face {
            0 | 1 | 2 | 3 => [[u0, v1], [u0, v0], [u1, v0], [u1, v1]],
            4 => [[u1, v1], [u1, v0], [u0, v0], [u0, v1]],
            _ => [[u0, v1], [u0, v0], [u1, v0], [u1, v1]],
        };
        let base = verts.len() as u32;
        for i in 0..4 {
            verts.push(BlockVertex {
                pos: points[i],
                normal: normal.to_array(),
                layer: SKIN_LAYER,
                shade: 0.9,
                uv: uv[i],
            });
        }
        idxs.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
}
