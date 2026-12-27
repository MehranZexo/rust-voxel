use super::BlockVertex;
use crate::world::block::{def, Block};
use crate::world::chunk::{Chunk, CHUNK_SIZE};
use crate::world::stream::ChunkNeighborhood;

const FACE_SHADE: [f32; 6] = [0.80, 0.80, 1.00, 0.55, 0.80, 0.80];

#[inline]
fn face_index(axis: usize, direction: usize) -> usize {
    axis * 2 + (1 - direction)
}

pub fn mesh_chunk_greedy(chunk: &Chunk, neigh: &ChunkNeighborhood) -> super::MeshParts {
    let mut parts = super::MeshParts {
        opaque_verts: Vec::new(),
        opaque_idxs: Vec::new(),
        water_verts: Vec::new(),
        water_idxs: Vec::new(),
    };
    for water in [false, true] {
        let (verts, idxs) = if water {
            (&mut parts.water_verts, &mut parts.water_idxs)
        } else {
            (&mut parts.opaque_verts, &mut parts.opaque_idxs)
        };
        for axis in 0..3 {
            for direction in 0..2 {
                greedy_mesh_axis(chunk, neigh, axis, direction, water, verts, idxs);
            }
        }
    }
    parts
}

fn greedy_mesh_axis(
    chunk: &Chunk,
    neigh: &ChunkNeighborhood,
    axis: usize,
    direction: usize,
    water: bool,
    verts: &mut Vec<BlockVertex>,
    idxs: &mut Vec<u32>,
) {
    let u = (axis + 1) % 3;
    let v = (axis + 2) % 3;
    let n: i32 = if direction == 1 { 1 } else { -1 };
    let ox = neigh.cx * CHUNK_SIZE as i32;
    let oz = neigh.cz * CHUNK_SIZE as i32;
    let stride = neigh.stride() as i32;

    for s in (0..CHUNK_SIZE as i32).step_by(stride as usize) {
        let mut mask = [[None; 16]; 16];
        for vi in (0..CHUNK_SIZE as i32).step_by(stride as usize) {
            for ui in (0..CHUNK_SIZE as i32).step_by(stride as usize) {
                let mut c = [0i32; 3];
                c[axis] = s;
                c[u] = ui;
                c[v] = vi;
                let current = chunk.get(c[0] as usize, c[1] as usize, c[2] as usize);
                if current == Block::Air || (current == Block::Water) != water {
                    continue;
                }
                let mut nc = c;
                nc[axis] += n;
                let neighbor = neigh.get(ox + nc[0], nc[1], oz + nc[2]);
                if neighbor == Block::Air || (def(neighbor).transparent && neighbor != current) {
                    let mut occlusion = 0u8;
                    for tangent_axis in [u, v] {
                        for side in [-1, 1] {
                            let mut sample = c;
                            sample[tangent_axis] += side * stride;
                            let block = neigh.get(ox + sample[0], sample[1], oz + sample[2]);
                            if block != Block::Air && !def(block).transparent {
                                occlusion += 1;
                            }
                        }
                    }
                    let ao = 255u8.saturating_sub(occlusion * 22);
                    mask[(vi / stride) as usize][(ui / stride) as usize] =
                        Some((current, face_index(axis, direction), ao));
                }
            }
        }
        greedy_merge_mask(&mask, axis, direction, s, u, v, stride, verts, idxs);
    }
}

fn greedy_merge_mask(
    mask: &[[Option<(Block, usize, u8)>; 16]; 16],
    axis: usize,
    direction: usize,
    s: i32,
    u: usize,
    v: usize,
    stride: i32,
    verts: &mut Vec<BlockVertex>,
    idxs: &mut Vec<u32>,
) {
    let mut mask = *mask;
    let mask_size = (CHUNK_SIZE as i32 / stride) as usize;
    for vi in 0..mask_size {
        let mut ui = 0;
        while ui < mask_size {
            if let Some((block, fi, ao)) = mask[vi][ui] {
                let mut w = 1;
                while ui + w < mask_size && mask[vi][ui + w] == Some((block, fi, ao)) {
                    w += 1;
                }
                let mut h = 1;
                'rows: while vi + h < mask_size {
                    for k in 0..w {
                        if mask[vi + h][ui + k] != Some((block, fi, ao)) {
                            break 'rows;
                        }
                    }
                    h += 1;
                }
                for dv in 0..h {
                    for du in 0..w {
                        mask[vi + dv][ui + du] = None;
                    }
                }
                emit_rect(
                    verts,
                    idxs,
                    axis,
                    direction,
                    s,
                    u,
                    v,
                    ui * stride as usize,
                    vi * stride as usize,
                    w * stride as usize,
                    h * stride as usize,
                    block,
                    fi,
                    ao,
                );
                ui += w;
            } else {
                ui += 1;
            }
        }
    }
}

fn emit_rect(
    verts: &mut Vec<BlockVertex>,
    idxs: &mut Vec<u32>,
    axis: usize,
    direction: usize,
    s: i32,
    u: usize,
    v: usize,
    ui0: usize,
    vi0: usize,
    w: usize,
    h: usize,
    block: Block,
    fi: usize,
    ao: u8,
) {
    let plane = if direction == 1 { s + 1 } else { s } as f32;
    let u0 = ui0 as f32;
    let v0 = vi0 as f32;
    let wf = w as f32;
    let hf = h as f32;
    let bdef = def(block);
    let layer = bdef.faces[fi] as u32;
    let shade = FACE_SHADE[fi] * (ao as f32 / 255.0);
    let mut normal = [0.0f32; 3];
    normal[axis] = if direction == 1 { 1.0 } else { -1.0 };
    let duv: [(f32, f32); 4] = [(0.0, 0.0), (wf, 0.0), (wf, hf), (0.0, hf)];
    let base = verts.len() as u32;
    for (du, dv) in duv.iter() {
        let mut p = [0.0f32; 3];
        p[axis] = plane;
        p[u] = u0 + du;
        p[v] = v0 + dv;
        let uv = match axis {
            0 => [*dv, wf - *du],
            2 => [*du, hf - *dv],
            _ => [*du, *dv],
        };
        verts.push(BlockVertex {
            pos: p,
            normal,
            layer,
            shade,
            uv,
        });
    }
    if direction == 1 {
        idxs.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    } else {
        idxs.extend_from_slice(&[base, base + 2, base + 1, base, base + 3, base + 2]);
    }
}
