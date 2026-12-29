use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::engine::camera::FrustumPlane;
use crate::world::block::Block;
use crate::world::chunk::{Chunk, CHUNK_SIZE};
use crate::world::frustum::aabb_intersects_frustum;
use crate::world::mesh::BlockVertex;
use crate::world::stream::ChunkNeighborhood;

#[derive(Clone)]
pub struct ChunkMesh {
    pub verts: Vec<BlockVertex>,
    pub idxs: Vec<u32>,
    pub water_verts: Vec<BlockVertex>,
    pub water_idxs: Vec<u32>,
}

#[derive(Clone)]
pub struct World {
    pub seed: u32,
    chunks: HashMap<(i32, i32), Arc<Chunk>>,
    meshes: HashMap<(i32, i32), ChunkMesh>,
    dirty: HashSet<(i32, i32)>,
    mesh_ver: HashMap<(i32, i32), u64>,
    mesh_lod: HashMap<(i32, i32), u8>,
    edits: HashMap<(i32, i32, i32), Block>,
}

impl World {
    pub fn new(seed: u32) -> Self {
        Self {
            seed,
            chunks: HashMap::new(),
            meshes: HashMap::new(),
            dirty: HashSet::new(),
            mesh_ver: HashMap::new(),
            mesh_lod: HashMap::new(),
            edits: HashMap::new(),
        }
    }

    pub fn with_edits(seed: u32, edits: HashMap<(i32, i32, i32), Block>) -> Self {
        let mut world = Self::new(seed);
        world.edits = edits;
        world
    }

    pub fn edits(&self) -> &HashMap<(i32, i32, i32), Block> {
        &self.edits
    }
    pub fn chunk_count(&self) -> usize {
        self.chunks.len()
    }

    pub fn missing_chunks(&self, pcx: i32, pcz: i32, radius: i32) -> Vec<(i32, i32)> {
        let mut out = Vec::new();
        for cz in pcz - radius..=pcz + radius {
            for cx in pcx - radius..=pcx + radius {
                if !self.chunks.contains_key(&(cx, cz)) {
                    out.push((cx, cz));
                }
            }
        }
        out
    }

    pub fn unload_far(&mut self, pcx: i32, pcz: i32, keep: i32) -> Vec<(i32, i32)> {
        let removed: Vec<(i32, i32)> = self
            .chunks
            .keys()
            .copied()
            .filter(|(cx, cz)| (cx - pcx).abs() > keep || (cz - pcz).abs() > keep)
            .collect();
        for (cx, cz) in &removed {
            self.chunks.remove(&(*cx, *cz));
            self.meshes.remove(&(*cx, *cz));
            self.mesh_lod.remove(&(*cx, *cz));
            self.dirty.remove(&(*cx, *cz));
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, nz) = (cx + dx, cz + dz);
                if self.chunks.contains_key(&(nx, nz)) {
                    self.mark_dirty_with_neighbors(nx, nz);
                }
            }
        }
        removed
    }

    pub fn insert_generated(&mut self, cx: i32, cz: i32, chunk: Chunk) -> bool {
        if self.chunks.contains_key(&(cx, cz)) {
            return false;
        }
        let mut chunk = chunk;
        let ox = cx * CHUNK_SIZE as i32;
        let oz = cz * CHUNK_SIZE as i32;
        for (&(x, y, z), &block) in &self.edits {
            if x.div_euclid(CHUNK_SIZE as i32) == cx
                && z.div_euclid(CHUNK_SIZE as i32) == cz
                && (0..CHUNK_SIZE as i32).contains(&y)
            {
                chunk.set((x - ox) as usize, y as usize, (z - oz) as usize, block);
            }
        }
        self.chunks.insert((cx, cz), Arc::new(chunk));
        self.mark_dirty_with_neighbors(cx, cz);
        true
    }

    fn bump_version(&mut self, cx: i32, cz: i32) {
        let v = self.mesh_ver.entry((cx, cz)).or_insert(0);
        *v += 1;
    }

    fn mark_dirty_with_neighbors(&mut self, cx: i32, cz: i32) {
        self.bump_version(cx, cz);
        self.dirty.insert((cx, cz));
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nx, nz) = (cx + dx, cz + dz);
            if self.chunks.contains_key(&(nx, nz)) {
                self.bump_version(nx, nz);
                self.dirty.insert((nx, nz));
            }
        }
    }

    pub fn dirty_jobs(&mut self) -> Vec<(i32, i32, u64)> {
        if self.dirty.is_empty() {
            return Vec::new();
        }
        self.dirty
            .drain()
            .map(|(cx, cz)| {
                let v = self.mesh_ver.get(&(cx, cz)).copied().unwrap_or(0);
                (cx, cz, v)
            })
            .collect()
    }

    pub fn mark_all_dirty(&mut self) {
        let chunks: Vec<_> = self.chunks.keys().copied().collect();
        for (cx, cz) in chunks {
            self.bump_version(cx, cz);
            self.dirty.insert((cx, cz));
        }
    }

    pub fn center_chunk(&self, cx: i32, cz: i32) -> Option<Arc<Chunk>> {
        self.chunks.get(&(cx, cz)).cloned()
    }

    pub fn neighborhood(&self, cx: i32, cz: i32, lod_level: u8) -> ChunkNeighborhood {
        let mut chunks: [[Option<Arc<Chunk>>; 3]; 3] =
            [[None, None, None], [None, None, None], [None, None, None]];
        for dz in -1..=1i32 {
            for dx in -1..=1i32 {
                chunks[(dz + 1) as usize][(dx + 1) as usize] =
                    self.chunks.get(&(cx + dx, cz + dz)).cloned();
            }
        }
        ChunkNeighborhood {
            cx,
            cz,
            lod_level,
            chunks,
        }
    }

    pub fn accept_mesh(
        &mut self,
        cx: i32,
        cz: i32,
        version: u64,
        verts: Vec<BlockVertex>,
        idxs: Vec<u32>,
        water_verts: Vec<BlockVertex>,
        water_idxs: Vec<u32>,
    ) -> bool {
        if !self.chunks.contains_key(&(cx, cz)) {
            return false;
        }
        if self.mesh_ver.get(&(cx, cz)).copied().unwrap_or(0) != version {
            return false;
        }
        self.meshes.insert(
            (cx, cz),
            ChunkMesh {
                verts,
                idxs,
                water_verts,
                water_idxs,
            },
        );
        true
    }

    pub fn set_mesh_lod(&mut self, cx: i32, cz: i32, lod: u8) {
        self.mesh_lod.insert((cx, cz), lod);
    }

    /// چانک‌هایی که LOD مطلوبشان با LOD ذخیره‌شده فرق دارد را dirty کن.
    pub fn refresh_lod(&mut self, pcx: i32, pcz: i32) {
        let keys: Vec<(i32, i32)> = self.chunks.keys().copied().collect();
        for (cx, cz) in keys {
            let d = (cx - pcx).pow(2) + (cz - pcz).pow(2);
            let want = crate::world::lod::desired_lod(d);
            if let Some(&have) = self.mesh_lod.get(&(cx, cz)) {
                if have != want {
                    self.bump_version(cx, cz);
                    self.dirty.insert((cx, cz));
                }
            }
        }
    }

    pub fn get_mesh(&self, cx: i32, cz: i32) -> Option<&ChunkMesh> {
        self.meshes.get(&(cx, cz))
    }

    pub fn mesh_coordinates(&self) -> Vec<(i32, i32)> {
        self.meshes.keys().copied().collect()
    }

    pub fn chunk_aabb(&self, cx: i32, cz: i32) -> Option<(glam::Vec3, glam::Vec3)> {
        if !self.chunks.contains_key(&(cx, cz)) {
            return None;
        }
        let min = glam::Vec3::new(
            (cx * CHUNK_SIZE as i32) as f32,
            0.0,
            (cz * CHUNK_SIZE as i32) as f32,
        );
        let max = glam::Vec3::new(
            ((cx + 1) * CHUNK_SIZE as i32) as f32,
            CHUNK_SIZE as f32,
            ((cz + 1) * CHUNK_SIZE as i32) as f32,
        );
        Some((min, max))
    }

    pub fn visible_chunks(&self, planes: &[FrustumPlane; 6]) -> Vec<(i32, i32)> {
        self.chunks
            .keys()
            .filter(|(cx, cz)| {
                if let Some((min, max)) = self.chunk_aabb(*cx, *cz) {
                    aabb_intersects_frustum(min, max, planes)
                } else {
                    false
                }
            })
            .copied()
            .collect()
    }

    pub fn get_block(&self, wx: i32, wy: i32, wz: i32) -> Block {
        if wy < 0 || wy >= CHUNK_SIZE as i32 {
            return Block::Air;
        }
        let cx = wx.div_euclid(CHUNK_SIZE as i32);
        let cz = wz.div_euclid(CHUNK_SIZE as i32);
        let lx = wx.rem_euclid(CHUNK_SIZE as i32) as usize;
        let lz = wz.rem_euclid(CHUNK_SIZE as i32) as usize;
        match self.chunks.get(&(cx, cz)) {
            Some(c) => c.get(lx, wy as usize, lz),
            None => Block::Air,
        }
    }

    pub fn set_block(&mut self, wx: i32, wy: i32, wz: i32, b: Block) -> bool {
        if wy < 0 || wy >= CHUNK_SIZE as i32 {
            return false;
        }
        let cx = wx.div_euclid(CHUNK_SIZE as i32);
        let cz = wz.div_euclid(CHUNK_SIZE as i32);
        let lx = wx.rem_euclid(CHUNK_SIZE as i32) as usize;
        let lz = wz.rem_euclid(CHUNK_SIZE as i32) as usize;
        let ok = match self.chunks.get_mut(&(cx, cz)) {
            Some(c) => {
                Arc::make_mut(c).set(lx, wy as usize, lz, b);
                true
            }
            None => false,
        };
        if ok {
            self.edits.insert((wx, wy, wz), b);
            self.mark_dirty_with_neighbors(cx, cz);
        }
        ok
    }

    /// Apply a bounded server edit. Edits for chunks outside the local stream are
    /// retained so they are applied when those chunks are generated later.
    pub fn apply_remote_edit(&mut self, wx: i32, wy: i32, wz: i32, block: Block) -> bool {
        if !(0..CHUNK_SIZE as i32).contains(&wy)
            || wx.unsigned_abs() > 65_536
            || wz.unsigned_abs() > 65_536
            || (self.edits.len() >= 100_000 && !self.edits.contains_key(&(wx, wy, wz)))
        {
            return false;
        }
        self.edits.insert((wx, wy, wz), block);
        let cx = wx.div_euclid(CHUNK_SIZE as i32);
        let cz = wz.div_euclid(CHUNK_SIZE as i32);
        if let Some(chunk) = self.chunks.get_mut(&(cx, cz)) {
            Arc::make_mut(chunk).set(
                wx.rem_euclid(CHUNK_SIZE as i32) as usize,
                wy as usize,
                wz.rem_euclid(CHUNK_SIZE as i32) as usize,
                block,
            );
            self.mark_dirty_with_neighbors(cx, cz);
        }
        true
    }
}
