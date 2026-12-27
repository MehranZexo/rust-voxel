mod greedy;
use crate::world::chunk::Chunk;
use crate::world::stream::ChunkNeighborhood;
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

pub struct MeshParts {
    pub opaque_verts: Vec<BlockVertex>,
    pub opaque_idxs: Vec<u32>,
    pub water_verts: Vec<BlockVertex>,
    pub water_idxs: Vec<u32>,
}

pub fn mesh_chunk(chunk: &Chunk, neigh: &ChunkNeighborhood) -> MeshParts {
    greedy::mesh_chunk_greedy(chunk, neigh)
}
