use crate::gameplay::persistence;
use crate::gameplay::player::PlayerController;
use crate::world::World;
use std::fs;
use std::io;
use std::path::PathBuf;

#[derive(Clone)]
pub struct WorldEntry {
    pub name: String,
    pub seed: u32,
}

pub fn dir() -> PathBuf {
    PathBuf::from("worlds")
}

pub fn path_for(name: &str) -> PathBuf {
    dir().join(format!("{name}.dat"))
}

pub fn migrate_legacy() {
    let legacy = PathBuf::from("world.dat");
    if legacy.exists() && !dir().exists() {
        let _ = fs::create_dir_all(dir());
        let _ = fs::rename(&legacy, path_for("world"));
    }
}

pub fn list() -> Vec<WorldEntry> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(dir()) else {
        return out;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("dat") {
            continue;
        }
        let Some(name) = path.file_stem().and_then(|n| n.to_str()) else {
            continue;
        };
        if let Ok(bytes) = fs::read(&path) {
            if bytes.len() >= 12 && &bytes[0..8] == b"RVOXEL01" {
                let seed = u32::from_le_bytes(bytes[8..12].try_into().unwrap());
                out.push(WorldEntry {
                    name: name.to_owned(),
                    seed,
                });
            }
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

pub fn create(name: &str, seed: u32) -> io::Result<WorldEntry> {
    let clean: String = name
        .trim()
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    if clean.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "empty world name",
        ));
    }
    fs::create_dir_all(dir())?;
    let path = path_for(&clean);
    if path.exists() {
        return Err(io::Error::new(io::ErrorKind::AlreadyExists, "world exists"));
    }
    let world = World::new(seed);
    let player = PlayerController::new();
    persistence::save(&path, &world, &player)?;
    Ok(WorldEntry { name: clean, seed })
}

pub fn delete(name: &str) -> io::Result<()> {
    fs::remove_file(path_for(name))
}
