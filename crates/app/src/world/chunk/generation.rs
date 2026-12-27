use super::{Chunk, CHUNK_SIZE};
use crate::world::block::Block;
use noise::{NoiseFn, OpenSimplex};

pub fn generate_chunk(cx: i32, cz: i32, seed: u32) -> Chunk {
    let mut chunk = Chunk::new();
    let terrain = OpenSimplex::new(seed);
    let climate = OpenSimplex::new(seed.wrapping_add(0x51ed_270b));
    let moisture = OpenSimplex::new(seed.wrapping_add(0x2c1b_3c6d));
    let crystal = OpenSimplex::new(seed.wrapping_add(0x7f4a_7c15));
    for z in 0..CHUNK_SIZE {
        for x in 0..CHUNK_SIZE {
            let wx = cx as f64 * CHUNK_SIZE as f64 + x as f64;
            let wz = cz as f64 * CHUNK_SIZE as f64 + z as f64;
            let n = terrain.get([wx * 0.055, wz * 0.055]) * 0.72
                + terrain.get([wx * 0.13, wz * 0.13]) * 0.28;
            let temperature = climate.get([wx * 0.012 + 71.0, wz * 0.012 - 39.0]);
            let wetness = moisture.get([wx * 0.021 - 23.0, wz * 0.021 + 91.0]);
            let height = ((n + 1.0) * 0.5 * 13.0 + 2.0).clamp(2.0, 15.0) as usize;
            let biome = classify_biome(temperature, wetness, height);
            for y in 0..CHUNK_SIZE {
                let vein = crystal.get([wx * 0.22, y as f64 * 0.22, wz * 0.22]);
                let b = if y > height {
                    if y <= 4 {
                        Block::Water
                    } else {
                        Block::Air
                    }
                } else if y == height {
                    match biome {
                        Biome::Desert => Block::Sand,
                        Biome::Snow => Block::Snow,
                        Biome::Highlands => Block::Stone,
                        Biome::Forest | Biome::Plains => Block::Grass,
                    }
                } else if y + 3 >= height {
                    match biome {
                        Biome::Desert if y + 1 < height => Block::Sandstone,
                        Biome::Desert => Block::Sand,
                        Biome::Snow | Biome::Forest | Biome::Plains => Block::Dirt,
                        Biome::Highlands => Block::Stone,
                    }
                } else if y > 1
                    && vein > 0.72
                    && tree_hash(wx as i32, wz as i32, seed ^ y as u32) % 29 == 0
                {
                    Block::Crystal
                } else {
                    Block::Stone
                };
                chunk.set(x, y, z, b);
            }
        }
    }

    // Structures stay inside their source chunk, keeping generation deterministic
    // regardless of worker order or which neighboring chunks are loaded.
    for z in 2..CHUNK_SIZE - 2 {
        for x in 2..CHUNK_SIZE - 2 {
            let wx = cx * CHUNK_SIZE as i32 + x as i32;
            let wz = cz * CHUNK_SIZE as i32 + z as i32;
            let temperature = climate.get([wx as f64 * 0.012 + 71.0, wz as f64 * 0.012 - 39.0]);
            let wetness = moisture.get([wx as f64 * 0.021 - 23.0, wz as f64 * 0.021 + 91.0]);
            let terrain_height = (0..CHUNK_SIZE).rev().find(|&y| {
                matches!(
                    chunk.get(x, y, z),
                    Block::Grass | Block::Sand | Block::Snow | Block::Stone
                )
            });
            let Some(ground) = terrain_height else {
                continue;
            };
            let biome = classify_biome(temperature, wetness, ground);
            if matches!(biome, Biome::Forest | Biome::Plains)
                && chunk.get(x, ground, z) == Block::Grass
            {
                let chance = if biome == Biome::Forest { 11 } else { 53 };
                if tree_hash(wx, wz, seed) % chance == 0 && ground + 6 < CHUNK_SIZE {
                    let trunk_height = if biome == Biome::Forest { 4 } else { 3 };
                    for y in ground + 1..=ground + trunk_height {
                        chunk.set(x, y, z, Block::Wood);
                    }
                    for dy in trunk_height - 1..=trunk_height + 1 {
                        let radius = if dy == trunk_height + 1 { 1i32 } else { 2i32 };
                        for dz in -radius..=radius {
                            for dx in -radius..=radius {
                                let nx = (x as i32 + dx) as usize;
                                let nz = (z as i32 + dz) as usize;
                                if dx.abs() + dz.abs() <= radius + 1
                                    && chunk.get(nx, ground + dy, nz) == Block::Air
                                {
                                    chunk.set(nx, ground + dy, nz, Block::Leaf);
                                }
                            }
                        }
                    }
                }
            }
            if biome == Biome::Snow
                && tree_hash(wx, wz, seed ^ 0x71a9) % 19 == 0
                && ground + 7 < CHUNK_SIZE
                && chunk.get(x, ground, z) == Block::Snow
            {
                for y in ground + 1..=ground + 5 {
                    chunk.set(x, y, z, Block::Wood);
                }
                for (dy, radius) in [(2, 2i32), (3, 2), (4, 1), (5, 1), (6, 0)] {
                    for dz in -radius..=radius {
                        for dx in -radius..=radius {
                            let nx = (x as i32 + dx) as usize;
                            let nz = (z as i32 + dz) as usize;
                            if dx.abs() + dz.abs() <= radius + 1
                                && chunk.get(nx, ground + dy, nz) == Block::Air
                            {
                                chunk.set(nx, ground + dy, nz, Block::Snow);
                            }
                        }
                    }
                }
            }
            if biome == Biome::Desert
                && tree_hash(wx, wz, seed ^ 0xa531) % 271 == 0
                && ground + 3 < CHUNK_SIZE
                && chunk.get(x, ground, z) == Block::Sand
            {
                // Tiny buried ruin fragments add a second recognizable desert structure.
                for y in ground + 1..=ground + 2 {
                    chunk.set(x, y, z, Block::Sandstone);
                }
            }
        }
    }
    chunk
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Biome {
    Plains,
    Forest,
    Desert,
    Snow,
    Highlands,
}

fn classify_biome(temperature: f64, wetness: f64, height: usize) -> Biome {
    if height >= 12 {
        Biome::Highlands
    } else if temperature < -0.36 {
        Biome::Snow
    } else if temperature > 0.32 && wetness < 0.08 {
        Biome::Desert
    } else if wetness > 0.04 {
        Biome::Forest
    } else {
        Biome::Plains
    }
}

fn tree_hash(x: i32, z: i32, seed: u32) -> u32 {
    let mut h = seed ^ (x as u32).wrapping_mul(0x9e37_79b9) ^ (z as u32).wrapping_mul(0x85eb_ca6b);
    h ^= h >> 16;
    h = h.wrapping_mul(0x7feb_352d);
    h ^= h >> 15;
    h
}
