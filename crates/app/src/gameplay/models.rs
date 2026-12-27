use crate::world::block::{def, Block};
use crate::world::mesh::BlockVertex;
use glam::Vec3;

pub(crate) fn append_humanoid(
    verts: &mut Vec<BlockVertex>,
    idxs: &mut Vec<u32>,
    p: Vec3,
    yaw: f32,
    speed: f32,
    time: f32,
) {
    super::skin_model::append_humanoid(verts, idxs, p, yaw, speed, time);
}

pub(crate) fn rotate_vertices(verts: &mut [BlockVertex], origin: Vec3, yaw: f32) {
    let (sin, cos) = yaw.sin_cos();
    for vertex in verts {
        let p = Vec3::from_array(vertex.pos) - origin;
        vertex.pos[0] = origin.x + p.x * cos + p.z * sin;
        vertex.pos[2] = origin.z - p.x * sin + p.z * cos;
        let n = Vec3::from_array(vertex.normal);
        vertex.normal[0] = n.x * cos + n.z * sin;
        vertex.normal[2] = -n.x * sin + n.z * cos;
    }
}

pub(crate) fn append_box(
    verts: &mut Vec<BlockVertex>,
    idxs: &mut Vec<u32>,
    min: Vec3,
    max: Vec3,
    block: Block,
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
            0,
        ),
        (
            -Vec3::X,
            [
                [min.x, min.y, max.z],
                [min.x, max.y, max.z],
                [min.x, max.y, min.z],
                [min.x, min.y, min.z],
            ],
            1,
        ),
        (
            Vec3::Y,
            [
                [min.x, max.y, min.z],
                [min.x, max.y, max.z],
                [max.x, max.y, max.z],
                [max.x, max.y, min.z],
            ],
            2,
        ),
        (
            -Vec3::Y,
            [
                [min.x, min.y, max.z],
                [min.x, min.y, min.z],
                [max.x, min.y, min.z],
                [max.x, min.y, max.z],
            ],
            3,
        ),
        (
            Vec3::Z,
            [
                [max.x, min.y, max.z],
                [max.x, max.y, max.z],
                [min.x, max.y, max.z],
                [min.x, min.y, max.z],
            ],
            4,
        ),
        (
            -Vec3::Z,
            [
                [min.x, min.y, min.z],
                [min.x, max.y, min.z],
                [max.x, max.y, min.z],
                [max.x, min.y, min.z],
            ],
            5,
        ),
    ];
    let tile = def(block).faces;
    for (normal, points, face) in faces {
        let base = verts.len() as u32;
        for (index, point) in points.into_iter().enumerate() {
            verts.push(BlockVertex {
                pos: point,
                normal: normal.to_array(),
                layer: tile[face] as u32,
                shade: 0.9,
                uv: [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]][index],
            });
        }
        idxs.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
}
