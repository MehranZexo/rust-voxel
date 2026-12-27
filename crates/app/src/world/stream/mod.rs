mod neighborhood;
pub use neighborhood::ChunkNeighborhood;

use crate::world::chunk::generation::generate_chunk;
use crate::world::chunk::{Chunk, CHUNK_SIZE};
use crate::world::mesh::{mesh_chunk, BlockVertex};
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{mpsc, Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};

pub enum JobResult {
    Generated {
        cx: i32,
        cz: i32,
        chunk: Chunk,
    },
    Meshed {
        cx: i32,
        cz: i32,
        version: u64,
        verts: Vec<BlockVertex>,
        idxs: Vec<u32>,
        water_verts: Vec<BlockVertex>,
        water_idxs: Vec<u32>,
    },
}

enum JobKind {
    Generate {
        cx: i32,
        cz: i32,
    },
    Mesh {
        cx: i32,
        cz: i32,
        version: u64,
        chunk: Arc<Chunk>,
        neigh: ChunkNeighborhood,
    },
}

struct Job {
    dist: i32,
    seq: u64,
    kind: JobKind,
}

impl PartialEq for Job {
    fn eq(&self, other: &Self) -> bool {
        self.seq == other.seq
    }
}
impl Eq for Job {}
impl Ord for Job {
    fn cmp(&self, other: &Self) -> Ordering {
        other.dist.cmp(&self.dist).then(self.seq.cmp(&other.seq))
    }
}
impl PartialOrd for Job {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub struct ChunkStreamer {
    queue: Arc<Mutex<BinaryHeap<Job>>>,
    cvar: Arc<Condvar>,
    quit: Arc<AtomicBool>,
    results: Receiver<JobResult>,
    workers: Vec<JoinHandle<()>>,
    seq: u64,
    pending_gen: HashSet<(i32, i32)>,
    pending_mesh: HashMap<(i32, i32), u64>,
}

impl ChunkStreamer {
    pub fn new(seed: u32, num_workers: usize) -> Self {
        let (tx, rx) = mpsc::channel();
        let queue = Arc::new(Mutex::new(BinaryHeap::new()));
        let cvar = Arc::new(Condvar::new());
        let quit = Arc::new(AtomicBool::new(false));

        let mut workers = Vec::with_capacity(num_workers);
        for _ in 0..num_workers {
            let q = queue.clone();
            let cv = cvar.clone();
            let qt = quit.clone();
            let tx = tx.clone();
            workers.push(thread::spawn(move || worker_loop(seed, q, cv, qt, tx)));
        }

        Self {
            queue,
            cvar,
            quit,
            results: rx,
            workers,
            seq: 0,
            pending_gen: HashSet::new(),
            pending_mesh: HashMap::new(),
        }
    }

    fn next_seq(&mut self) -> u64 {
        self.seq += 1;
        self.seq
    }

    fn push(&self, job: Job) {
        self.queue.lock().unwrap().push(job);
        self.cvar.notify_one();
    }

    pub fn request_generate(&mut self, cx: i32, cz: i32, dist: i32) {
        if !self.pending_gen.insert((cx, cz)) {
            return;
        }
        let seq = self.next_seq();
        self.push(Job {
            dist,
            seq,
            kind: JobKind::Generate { cx, cz },
        });
    }

    pub fn request_mesh(
        &mut self,
        cx: i32,
        cz: i32,
        version: u64,
        dist: i32,
        chunk: Arc<Chunk>,
        neigh: ChunkNeighborhood,
    ) {
        self.pending_mesh.insert((cx, cz), version);
        let seq = self.next_seq();
        self.push(Job {
            dist,
            seq,
            kind: JobKind::Mesh {
                cx,
                cz,
                version,
                chunk,
                neigh,
            },
        });
    }

    pub fn mesh_in_flight(&self, cx: i32, cz: i32, version: u64) -> bool {
        self.pending_mesh.get(&(cx, cz)) == Some(&version)
    }

    pub fn poll_results(&mut self) -> Vec<JobResult> {
        let mut out = Vec::new();
        while let Ok(res) = self.results.try_recv() {
            match &res {
                JobResult::Generated { cx, cz, .. } => {
                    self.pending_gen.remove(&(*cx, *cz));
                }
                JobResult::Meshed {
                    cx, cz, version, ..
                } => {
                    if self.pending_mesh.get(&(*cx, *cz)) == Some(version) {
                        self.pending_mesh.remove(&(*cx, *cz));
                    }
                }
            }
            out.push(res);
        }
        out
    }
}

impl Drop for ChunkStreamer {
    fn drop(&mut self) {
        self.quit.store(true, AtomicOrdering::SeqCst);
        self.cvar.notify_all();
        for w in self.workers.drain(..) {
            let _ = w.join();
        }
    }
}

fn worker_loop(
    seed: u32,
    queue: Arc<Mutex<BinaryHeap<Job>>>,
    cvar: Arc<Condvar>,
    quit: Arc<AtomicBool>,
    tx: Sender<JobResult>,
) {
    loop {
        let job = {
            let mut q = queue.lock().unwrap();
            while q.is_empty() {
                if quit.load(AtomicOrdering::SeqCst) {
                    return;
                }
                q = cvar.wait(q).unwrap();
                if quit.load(AtomicOrdering::SeqCst) {
                    return;
                }
            }
            q.pop().unwrap()
        };
        match job.kind {
            JobKind::Generate { cx, cz } => {
                let chunk = generate_chunk(cx, cz, seed);
                if tx.send(JobResult::Generated { cx, cz, chunk }).is_err() {
                    return;
                }
            }
            JobKind::Mesh {
                cx,
                cz,
                version,
                chunk,
                neigh,
            } => {
                let _span =
                    tracing::trace_span!("chunk.mesh", cx, cz, lod = neigh.lod_level).entered();
                let mut parts = mesh_chunk(&chunk, &neigh);
                let ox = (cx * CHUNK_SIZE as i32) as f32;
                let oz = (cz * CHUNK_SIZE as i32) as f32;
                for v in parts
                    .opaque_verts
                    .iter_mut()
                    .chain(parts.water_verts.iter_mut())
                {
                    v.pos[0] += ox;
                    v.pos[2] += oz;
                }
                if tx
                    .send(JobResult::Meshed {
                        cx,
                        cz,
                        version,
                        verts: parts.opaque_verts,
                        idxs: parts.opaque_idxs,
                        water_verts: parts.water_verts,
                        water_idxs: parts.water_idxs,
                    })
                    .is_err()
                {
                    return;
                }
            }
        }
    }
}
