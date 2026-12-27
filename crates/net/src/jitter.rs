use std::collections::BTreeMap;

/// Small packet buffer for unreliable 20 ms voice frames. It waits for the
/// configured number of frames before playback and skips missing sequence ids.
pub struct JitterBuffer {
    frames: BTreeMap<u16, Vec<u8>>,
    next_sequence: Option<u16>,
    target_frames: usize,
}

impl JitterBuffer {
    pub fn new(target_frames: usize) -> Self {
        Self {
            frames: BTreeMap::new(),
            next_sequence: None,
            target_frames: target_frames.clamp(2, 4),
        }
    }
    pub fn push(&mut self, sequence: u16, frame: Vec<u8>) {
        if self.next_sequence.is_none() {
            self.next_sequence = Some(sequence);
        }
        self.frames.entry(sequence).or_insert(frame);
        while self.frames.len() > 12 {
            if let Some(key) = self.frames.keys().next().copied() {
                self.frames.remove(&key);
            }
        }
    }
    pub fn pop(&mut self) -> Option<Vec<u8>> {
        if self.frames.len() < self.target_frames {
            return None;
        }
        let expected = self.next_sequence?;
        let result = self.frames.remove(&expected).or_else(|| {
            let next = self
                .frames
                .keys()
                .copied()
                .min_by_key(|candidate| candidate.wrapping_sub(expected))?;
            self.frames.remove(&next)
        });
        self.next_sequence = Some(expected.wrapping_add(1));
        result
    }
    pub fn len(&self) -> usize {
        self.frames.len()
    }
    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }
}
