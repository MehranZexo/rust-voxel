// stub
use super::block_registry::{def, Block};
use super::chunk::{Chunk, CHUNK_SIZE};
use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
pub struct BlockVertex {
    pub pos: [f32; 3],
    pub normal: [f32; 3],
    pub layer: u32,
    pub shade: f32,
    pub uv: [f32; 2],
}

impl BlockVertex {
    pub fn desc() -> wgpu::VertexBufferLayout<'static> {
        const ATTRS: [wgpu::VertexAttribute; 5] = [
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x3,
                offset: 0,
                shader_location: 0,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x3,
                offset: 12,
                shader_location: 1,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Uint32,
                offset: 24,
                shader_location: 2,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32,
                offset: 28,
                shader_location: 3,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x2,
                offset: 32,
                shader_location: 4,
            },
        ];
        wgpu::VertexBufferLayout {
            array_stride: 40,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &ATTRS,
        }
    }
}

// face index -> direction, shade
const FACE_DIRS: [(i32, i32, i32); 6] = [
    (1, 0, 0),  // +X
    (-1, 0, 0), // -X
    (0, 1, 0),  // +Y
    (0, -1, 0), // -Y
    (0, 0, 1),  // +Z
    (0, 0, -1), // -Z
];

const FACE_SHADE: [f32; 6] = [0.80, 0.80, 1.00, 0.55, 0.80, 0.80];

fn emit_quad(
    verts: &mut Vec<BlockVertex>,
    idxs: &mut Vec<u32>,
    positions: [[f32; 3]; 4],
    layer: u32,
    shade: f32,
    normal: [f32; 3],
) {
    let base = verts.len() as u32;
    let uvs = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    for i in 0..4 {
        verts.push(BlockVertex {
            pos: positions[i],
            normal,
            layer,
            shade,
            uv: uvs[i],
        });
    }
    idxs.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

pub fn mesh_chunk(chunk: &Chunk) -> (Vec<BlockVertex>, Vec<u32>) {
    let mut verts = Vec::new();
    let mut idxs = Vec::new();

    let s = CHUNK_SIZE as i32;

    for y in 0..CHUNK_SIZE {
        for z in 0..CHUNK_SIZE {
            for x in 0..CHUNK_SIZE {
                let block = chunk.get(x, y, z);
                if block == Block::Air {
                    continue;
                }
                let bdef = def(block);

                for (face_idx, dir) in FACE_DIRS.iter().enumerate() {
                    let nx = x as i32 + dir.0;
                    let ny = y as i32 + dir.1;
                    let nz = z as i32 + dir.2;

                    let neighbor = if nx < 0 || ny < 0 || nz < 0 || nx >= s || ny >= s || nz >= s {
                        Block::Air
                    } else {
                        chunk.get(nx as usize, ny as usize, nz as usize)
                    };

                    if neighbor != Block::Air {
                        let ndef = def(neighbor);
                        if !ndef.transparent {
                            continue;
                        }
                    }

                    let layer = bdef.faces[face_idx] as u32;
                    let shade = FACE_SHADE[face_idx];
                    let normal = [dir.0 as f32, dir.1 as f32, dir.2 as f32];

                    let fx = x as f32;
                    let fy = y as f32;
                    let fz = z as f32;

                    let positions = match face_idx {
                        0 => [
                            // +X
                            [fx + 1.0, fy, fz],
                            [fx + 1.0, fy + 1.0, fz],
                            [fx + 1.0, fy + 1.0, fz + 1.0],
                            [fx + 1.0, fy, fz + 1.0],
                        ],
                        1 => [
                            // -X
                            [fx, fy, fz],
                            [fx, fy, fz + 1.0],
                            [fx, fy + 1.0, fz + 1.0],
                            [fx, fy + 1.0, fz],
                        ],
                        2 => [
                            // +Y
                            [fx, fy + 1.0, fz],
                            [fx, fy + 1.0, fz + 1.0],
                            [fx + 1.0, fy + 1.0, fz + 1.0],
                            [fx + 1.0, fy + 1.0, fz],
                        ],
                        3 => [
                            // -Y
                            [fx, fy, fz],
                            [fx + 1.0, fy, fz],
                            [fx + 1.0, fy, fz + 1.0],
                            [fx, fy, fz + 1.0],
                        ],
                        4 => [
                            // +Z
                            [fx, fy, fz + 1.0],
                            [fx + 1.0, fy, fz + 1.0],
                            [fx + 1.0, fy + 1.0, fz + 1.0],
                            [fx, fy + 1.0, fz + 1.0],
                        ],
                        5 => [
                            // -Z
                            [fx, fy, fz],
                            [fx, fy + 1.0, fz],
                            [fx + 1.0, fy + 1.0, fz],
                            [fx + 1.0, fy, fz],
                        ],
                        _ => unreachable!(),
                    };

                    emit_quad(&mut verts, &mut idxs, positions, layer, shade, normal);
                }
            }
        }
    }

    (verts, idxs)
}
