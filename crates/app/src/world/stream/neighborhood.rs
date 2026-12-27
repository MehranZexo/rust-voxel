use crate::world::block::Block;
use crate::world::chunk::{Chunk, CHUNK_SIZE};
use std::sync::Arc;

#[derive(Clone)]
pub struct ChunkNeighborhood {
    pub cx: i32,
    pub cz: i32,
    pub lod_level: u8, // 0=1x1, 1=2x2, 2=4x4
    pub chunks: [[Option<Arc<Chunk>>; 3]; 3],
}

impl ChunkNeighborhood {
    pub fn get(&self, wx: i32, wy: i32, wz: i32) -> Block {
        if wy < 0 || wy >= CHUNK_SIZE as i32 {
            return Block::Air;
        }
        let cx = wx.div_euclid(CHUNK_SIZE as i32);
        let cz = wz.div_euclid(CHUNK_SIZE as i32);
        let lx = wx.rem_euclid(CHUNK_SIZE as i32) as usize;
        let lz = wz.rem_euclid(CHUNK_SIZE as i32) as usize;
        let dx = cx - self.cx;
        let dz = cz - self.cz;
        if dx.abs() > 1 || dz.abs() > 1 {
            return Block::Air;
        }
        match &self.chunks[(dz + 1) as usize][(dx + 1) as usize] {
            Some(c) => c.get(lx, wy as usize, lz),
            None => Block::Air,
        }
    }

    pub fn stride(&self) -> usize {
        match self.lod_level {
            0 => 1,
            1 => 2,
            _ => 4,
        }
    }
}
