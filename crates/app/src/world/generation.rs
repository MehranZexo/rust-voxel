// stub
use super::block_registry::Block;
use super::chunk::{Chunk, CHUNK_SIZE};
use noise::{NoiseFn, OpenSimplex};

pub fn generate_chunk(cx: i32, cz: i32, seed: u32) -> Chunk {
    let mut chunk = Chunk::new();
    let noise = OpenSimplex::new(seed);

    for z in 0..CHUNK_SIZE {
        for x in 0..CHUNK_SIZE {
            let wx = cx as f64 * CHUNK_SIZE as f64 + x as f64;
            let wz = cz as f64 * CHUNK_SIZE as f64 + z as f64;

            let n = noise.get([wx * 0.07, wz * 0.07]);
            let height = ((n + 1.0) * 0.5 * 10.0 + 4.0).clamp(2.0, 14.0) as usize;

            for y in 0..CHUNK_SIZE {
                let b = if y > height {
                    Block::Air
                } else if y == height {
                    Block::Grass
                } else if y + 2 >= height {
                    Block::Dirt
                } else {
                    Block::Stone
                };
                chunk.set(x, y, z, b);
            }
        }
    }

    chunk
}
