use crate::gameplay::player::PlayerController;
use crate::world::block::Block;
use crate::world::World;
use glam::Vec3;
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::Path;

const MAGIC: &[u8; 8] = b"RVOXEL01";

pub struct SaveData {
    pub seed: u32,
    pub player_pos: Vec3,
    pub edits: HashMap<(i32, i32, i32), Block>,
}

pub fn save(path: &Path, world: &World, player: &PlayerController) -> io::Result<()> {
    let mut bytes = Vec::with_capacity(32 + world.edits().len() * 13);
    bytes.extend_from_slice(MAGIC);
    bytes.extend_from_slice(&world.seed.to_le_bytes());
    for v in [player.pos.x, player.pos.y, player.pos.z] {
        bytes.extend_from_slice(&v.to_le_bytes());
    }
    bytes.extend_from_slice(&(world.edits().len() as u32).to_le_bytes());
    let mut edits: Vec<_> = world.edits().iter().collect();
    edits.sort_by_key(|(pos, _)| **pos);
    for (&(x, y, z), &block) in edits {
        bytes.extend_from_slice(&x.to_le_bytes());
        bytes.extend_from_slice(&y.to_le_bytes());
        bytes.extend_from_slice(&z.to_le_bytes());
        bytes.push(block as u8);
    }
    fs::write(path, bytes)
}

pub fn load(path: &Path) -> io::Result<SaveData> {
    let bytes = fs::read(path)?;
    let mut cursor = 0;
    if take(&bytes, &mut cursor, 8)? != MAGIC {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid world file",
        ));
    }
    let seed = read_u32(&bytes, &mut cursor)?;
    let player_pos = Vec3::new(
        read_f32(&bytes, &mut cursor)?,
        read_f32(&bytes, &mut cursor)?,
        read_f32(&bytes, &mut cursor)?,
    );
    if !player_pos.is_finite() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid player position",
        ));
    }
    let count = read_u32(&bytes, &mut cursor)? as usize;
    if count > 10_000_000 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "too many block edits",
        ));
    }
    let mut edits = HashMap::with_capacity(count);
    for _ in 0..count {
        let x = read_i32(&bytes, &mut cursor)?;
        let y = read_i32(&bytes, &mut cursor)?;
        let z = read_i32(&bytes, &mut cursor)?;
        let raw = *take(&bytes, &mut cursor, 1)?.first().unwrap();
        let block = match raw {
            0 => Block::Air,
            1 => Block::Grass,
            2 => Block::Dirt,
            3 => Block::Stone,
            4 => Block::Sand,
            5 => Block::Wood,
            6 => Block::Leaf,
            7 => Block::Water,
            8 => Block::Snow,
            9 => Block::Sandstone,
            10 => Block::Crystal,
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "invalid block id",
                ))
            }
        };
        edits.insert((x, y, z), block);
    }
    if cursor != bytes.len() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "trailing world data",
        ));
    }
    Ok(SaveData {
        seed,
        player_pos,
        edits,
    })
}

fn take<'a>(bytes: &'a [u8], cursor: &mut usize, len: usize) -> io::Result<&'a [u8]> {
    let end = cursor
        .checked_add(len)
        .filter(|end| *end <= bytes.len())
        .ok_or_else(|| io::Error::new(io::ErrorKind::UnexpectedEof, "truncated world file"))?;
    let result = &bytes[*cursor..end];
    *cursor = end;
    Ok(result)
}

fn read_u32(bytes: &[u8], cursor: &mut usize) -> io::Result<u32> {
    Ok(u32::from_le_bytes(
        take(bytes, cursor, 4)?.try_into().unwrap(),
    ))
}
fn read_i32(bytes: &[u8], cursor: &mut usize) -> io::Result<i32> {
    Ok(i32::from_le_bytes(
        take(bytes, cursor, 4)?.try_into().unwrap(),
    ))
}
fn read_f32(bytes: &[u8], cursor: &mut usize) -> io::Result<f32> {
    Ok(f32::from_le_bytes(
        take(bytes, cursor, 4)?.try_into().unwrap(),
    ))
}
