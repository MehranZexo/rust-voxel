use audiopus::coder::{Decoder, Encoder};
use audiopus::{Application, Channels, SampleRate};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, Stream, StreamConfig};
use net::JitterBuffer;
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

pub const SAMPLE_RATE: u32 = 48_000;
pub const FRAME_SAMPLES: usize = 960; // 20 ms at 48 kHz mono
pub const OPUS_BITRATE: i32 = 24_000;

// ============================================================
// AudioInfo — device enumeration
// ============================================================
#[derive(Clone)]
pub struct AudioInfo {
    pub host_name: String,
    pub input_devices: Vec<String>,
    pub output_devices: Vec<String>,
    pub default_input: Option<String>,
    pub default_output: Option<String>,
}

impl AudioInfo {
    pub fn probe() -> Self {
        let host = cpal::default_host();
        let host_name = host.id().name().to_string();
        let input_devices: Vec<String> = host
            .input_devices()
            .map(|devs| {
                devs.map(|d| d.name().unwrap_or_else(|_| "?".into()))
                    .collect()
            })
            .unwrap_or_default();
        let output_devices: Vec<String> = host
            .output_devices()
            .map(|devs| {
                devs.map(|d| d.name().unwrap_or_else(|_| "?".into()))
                    .collect()
            })
            .unwrap_or_default();
        let default_input = host.default_input_device().and_then(|d| d.name().ok());
        let default_output = host.default_output_device().and_then(|d| d.name().ok());
        Self {
            host_name,
            input_devices,
            output_devices,
            default_input,
            default_output,
        }
    }
}

// ============================================================
// CaptureStats
// ============================================================
#[derive(Clone)]
pub struct CaptureStats {
    pub total_samples: u64,
    pub rms: f32,
    pub peak: f32,
    pub sample_rate: u32,
    pub channels: u16,
    pub last_sample_age_secs: f32,
}

// ============================================================
// VoiceStats — extended with remote stats
// ============================================================
#[derive(Clone, Default)]
pub struct VoiceStats {
    pub frames_encoded: u64,
    pub frames_decoded_local: u64,
    pub frames_decoded_remote: u64,
    pub last_opus_bytes: usize,
    pub encode_errors: u64,
    pub decode_errors: u64,
    pub remote_senders: usize,
    pub remote_frames_received: u64,
}

// ============================================================
// MonitorSettings — runtime toggles
// ============================================================
pub struct MonitorSettings {
    pub local_monitor: AtomicBool,
    pub push_to_talk: AtomicBool,
    pub muted: AtomicBool,
}

impl MonitorSettings {
    pub fn new() -> Self {
        Self {
            local_monitor: AtomicBool::new(false),
            push_to_talk: AtomicBool::new(false),
            muted: AtomicBool::new(false),
        }
    }
    pub fn set_local_monitor(&self, v: bool) {
        self.local_monitor.store(v, Ordering::Relaxed);
    }
    pub fn is_local_monitor(&self) -> bool {
        self.local_monitor.load(Ordering::Relaxed)
    }
    pub fn set_ptt(&self, v: bool) {
        self.push_to_talk.store(v, Ordering::Relaxed);
    }
    pub fn is_ptt(&self) -> bool {
        self.push_to_talk.load(Ordering::Relaxed)
    }
    pub fn set_muted(&self, v: bool) {
        self.muted.store(v, Ordering::Relaxed);
    }
    pub fn is_muted(&self) -> bool {
        self.muted.load(Ordering::Relaxed)
    }
}

// ============================================================
// AudioCapture
// ============================================================
pub struct AudioCapture {
    _stream: Stream,
    pub stats: Arc<Mutex<CaptureStats>>,
    last_sample_at: Arc<Mutex<std::time::Instant>>,
    pending: Arc<Mutex<VecDeque<f32>>>,
}

impl AudioCapture {
    pub fn start(frame_tx: std::sync::mpsc::Sender<Vec<f32>>) -> Result<Self, String> {
        Self::start_with_device(None, frame_tx)
    }

    pub fn start_with_device(
        device_name: Option<&str>,
        frame_tx: std::sync::mpsc::Sender<Vec<f32>>,
    ) -> Result<Self, String> {
        let host = cpal::default_host();
        let device = match device_name {
            Some(name) => host
                .input_devices()
                .map_err(|e| format!("enumerate input devices: {e}"))?
                .find(|d| d.name().map(|n| n == name).unwrap_or(false))
                .or_else(|| host.default_input_device())
                .ok_or_else(|| format!("input device not found: {name}"))?,
            None => host
                .default_input_device()
                .ok_or_else(|| "no default input device".to_string())?,
        };

        let supported = device
            .default_input_config()
            .map_err(|e| format!("default_input_config failed: {e}"))?;

        let sample_rate = supported.sample_rate().0;
        let channels = supported.channels();
        let format = supported.sample_format();
        let config: StreamConfig = supported.into();

        let stats = Arc::new(Mutex::new(CaptureStats {
            total_samples: 0,
            rms: 0.0,
            peak: 0.0,
            sample_rate,
            channels,
            last_sample_age_secs: 0.0,
        }));
        let last_sample_at = Arc::new(Mutex::new(std::time::Instant::now()));
        let pending = Arc::new(Mutex::new(VecDeque::<f32>::new()));

        let stats_cb = stats.clone();
        let last_cb = last_sample_at.clone();
        let pending_cb = pending.clone();
        let tx_cb = frame_tx.clone();
        let ch = channels as usize;
        let sr = sample_rate as usize;

        let err_fn = |err| tracing::warn!("audio capture stream error: {err}");

        let push_mono = move |samples: &[f32]| {
            let mut mono = Vec::with_capacity(samples.len() / ch);
            for chunk in samples.chunks_exact(ch) {
                let mut sum = 0.0f32;
                for &s in chunk {
                    sum += s;
                }
                mono.push(sum / ch as f32);
            }

            let mut sum_sq = 0.0f64;
            let mut peak = 0.0f32;
            for &s in &mono {
                sum_sq += (s as f64) * (s as f64);
                if s.abs() > peak {
                    peak = s.abs();
                }
            }
            if !mono.is_empty() {
                let rms = (sum_sq / mono.len() as f64).sqrt() as f32;
                let mut st = stats_cb.lock().unwrap();
                st.total_samples = st.total_samples.wrapping_add(mono.len() as u64);
                st.rms = st.rms * 0.85 + rms * 0.15;
                st.peak = st.peak * 0.85 + peak * 0.15;
                drop(st);
                *last_cb.lock().unwrap() = std::time::Instant::now();
            }

            let mono48 = if sr != SAMPLE_RATE as usize {
                resample_linear(&mono, sr, SAMPLE_RATE as usize)
            } else {
                mono
            };

            let mut p = pending_cb.lock().unwrap();
            p.extend(mono48);
            while p.len() >= FRAME_SAMPLES {
                let frame: Vec<f32> = p.drain(..FRAME_SAMPLES).collect();
                let _ = tx_cb.send(frame);
            }
        };

        let stream = match format {
            SampleFormat::F32 => device.build_input_stream(
                &config,
                move |data: &[f32], _| push_mono(data),
                err_fn,
                None,
            ),
            SampleFormat::I16 => device.build_input_stream(
                &config,
                move |data: &[i16], _| {
                    let f: Vec<f32> = data.iter().map(|&s| s as f32 / i16::MAX as f32).collect();
                    push_mono(&f)
                },
                err_fn,
                None,
            ),
            SampleFormat::U16 => device.build_input_stream(
                &config,
                move |data: &[u16], _| {
                    let f: Vec<f32> = data
                        .iter()
                        .map(|&s| (s as f32 - 32768.0) / 32768.0)
                        .collect();
                    push_mono(&f)
                },
                err_fn,
                None,
            ),
            other => return Err(format!("unsupported sample format: {other:?}")),
        }
        .map_err(|e| format!("build_input_stream failed: {e}"))?;

        stream
            .play()
            .map_err(|e| format!("stream.play() failed: {e}"))?;

        tracing::info!(
            "audio capture started: {} Hz, {} ch, format {:?}",
            sample_rate,
            channels,
            format
        );

        Ok(Self {
            _stream: stream,
            stats,
            last_sample_at,
            pending,
        })
    }

    pub fn snapshot(&self) -> CaptureStats {
        let mut s = self.stats.lock().unwrap().clone();
        s.last_sample_age_secs = self.last_sample_at.lock().unwrap().elapsed().as_secs_f32();
        s
    }
}

// ============================================================
// AudioOutput
// ============================================================
type SampleQueue = Arc<Mutex<VecDeque<f32>>>;

pub struct AudioOutput {
    _stream: Stream,
    queue: SampleQueue,
    pub sample_rate: u32,
    pub channels: u16,
}

impl AudioOutput {
    pub fn start() -> Result<Self, String> {
        Self::start_with_device(None)
    }

    pub fn start_with_device(device_name: Option<&str>) -> Result<Self, String> {
        let host = cpal::default_host();
        let device = match device_name {
            Some(name) => host
                .output_devices()
                .map_err(|e| format!("enumerate output devices: {e}"))?
                .find(|d| d.name().map(|n| n == name).unwrap_or(false))
                .or_else(|| host.default_output_device())
                .ok_or_else(|| format!("output device not found: {name}"))?,
            None => host
                .default_output_device()
                .ok_or_else(|| "no default output device".to_string())?,
        };

        let supported = device
            .default_output_config()
            .map_err(|e| format!("default_output_config failed: {e}"))?;

        let sample_rate = supported.sample_rate().0;
        let channels = supported.channels();
        let format = supported.sample_format();
        let config: StreamConfig = supported.into();

        let queue: SampleQueue = Arc::new(Mutex::new(VecDeque::<f32>::new()));
        let queue_cb = queue.clone();
        let ch = channels as usize;

        let err_fn = |err| tracing::warn!("audio output stream error: {err}");

        let stream = match format {
            SampleFormat::F32 => {
                let q = queue_cb.clone();
                device.build_output_stream(
                    &config,
                    move |data: &mut [f32], _| {
                        let mut qq = q.lock().unwrap();
                        for frame in data.chunks_mut(ch) {
                            let s = qq.pop_front().unwrap_or(0.0);
                            for out in frame.iter_mut() {
                                *out = s;
                            }
                        }
                    },
                    err_fn,
                    None,
                )
            }
            SampleFormat::I16 => {
                let q = queue_cb.clone();
                device.build_output_stream(
                    &config,
                    move |data: &mut [i16], _| {
                        let mut qq = q.lock().unwrap();
                        for frame in data.chunks_mut(ch) {
                            let s = qq.pop_front().unwrap_or(0.0);
                            let v = (s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
                            for out in frame.iter_mut() {
                                *out = v;
                            }
                        }
                    },
                    err_fn,
                    None,
                )
            }
            SampleFormat::U16 => {
                let q = queue_cb.clone();
                device.build_output_stream(
                    &config,
                    move |data: &mut [u16], _| {
                        let mut qq = q.lock().unwrap();
                        for frame in data.chunks_mut(ch) {
                            let s = qq.pop_front().unwrap_or(0.0);
                            let v = ((s.clamp(-1.0, 1.0) + 1.0) * 0.5 * u16::MAX as f32) as u16;
                            for out in frame.iter_mut() {
                                *out = v;
                            }
                        }
                    },
                    err_fn,
                    None,
                )
            }
            other => return Err(format!("unsupported output sample format: {other:?}")),
        }
        .map_err(|e| format!("build_output_stream failed: {e}"))?;

        stream
            .play()
            .map_err(|e| format!("output stream.play() failed: {e}"))?;

        tracing::info!(
            "audio output started: {} Hz, {} ch, format {:?}",
            sample_rate,
            channels,
            format
        );

        Ok(Self {
            _stream: stream,
            queue,
            sample_rate,
            channels,
        })
    }

    pub fn queue_handle(&self) -> SampleQueue {
        self.queue.clone()
    }
}

pub fn push_output_samples(queue: &SampleQueue, samples: &[f32]) {
    let mut q = queue.lock().unwrap();
    q.extend(samples.iter().copied());
    while q.len() > (SAMPLE_RATE as usize * 2) {
        q.pop_front();
    }
}

// ============================================================
// VoiceInbox — jitter buffer per peer
// ============================================================
pub struct VoiceInbox {
    pub buffers: HashMap<u32, JitterBuffer>,
    pub stats: VoiceStats,
}

impl VoiceInbox {
    pub fn new() -> Self {
        Self {
            buffers: HashMap::new(),
            stats: VoiceStats::default(),
        }
    }

    pub fn push(&mut self, player_id: u32, sequence: u16, payload: Vec<u8>) {
        self.stats.remote_frames_received += 1;
        self.stats.remote_senders = self.buffers.len().max(1);
        let jb = self
            .buffers
            .entry(player_id)
            .or_insert_with(|| JitterBuffer::new(2));
        jb.push(sequence, payload);
    }

    pub fn pop_all(&mut self) -> Vec<(u32, Vec<u8>)> {
        let mut out = Vec::new();
        let ids: Vec<u32> = self.buffers.keys().copied().collect();
        for id in ids {
            if let Some(jb) = self.buffers.get_mut(&id) {
                while let Some(frame) = jb.pop() {
                    out.push((id, frame));
                }
            }
        }
        out
    }
}

// ============================================================
// Outgoing voice frames — worker → network
// ============================================================
pub struct VoiceOutbox {
    /// (sequence, payload)
    pub frames: Mutex<VecDeque<(u16, Vec<u8>)>>,
    pub next_seq: Mutex<u16>,
}

impl VoiceOutbox {
    pub fn new() -> Self {
        Self {
            frames: Mutex::new(VecDeque::new()),
            next_seq: Mutex::new(0),
        }
    }
    pub fn push(&self, payload: Vec<u8>) {
        let mut seq = self.next_seq.lock().unwrap();
        let s = *seq;
        *seq = seq.wrapping_add(1);
        drop(seq);
        self.frames.lock().unwrap().push_back((s, payload));
    }
    pub fn drain(&self) -> Vec<(u16, Vec<u8>)> {
        let mut q = self.frames.lock().unwrap();
        q.drain(..).collect()
    }
}

// ============================================================
// Opus monitor worker — takes SampleQueue, VoiceInbox, VoiceOutbox
// ============================================================
pub fn spawn_opus_worker(
    frame_rx: std::sync::mpsc::Receiver<Vec<f32>>,
    output_queue: SampleQueue,
    inbox: Arc<Mutex<VoiceInbox>>,
    outbox: Arc<VoiceOutbox>,
    settings: Arc<MonitorSettings>,
    stats: Arc<Mutex<VoiceStats>>,
    quit: Arc<AtomicBool>,
) -> std::thread::JoinHandle<()> {
    std::thread::Builder::new()
        .name("opus-worker".into())
        .spawn(move || {
            let mut encoder =
                match Encoder::new(SampleRate::Hz48000, Channels::Mono, Application::Voip) {
                    Ok(e) => e,
                    Err(err) => {
                        tracing::error!("opus encoder init failed: {err}");
                        return;
                    }
                };
            if let Err(err) = encoder.set_bitrate(audiopus::Bitrate::BitsPerSecond(OPUS_BITRATE)) {
                tracing::warn!("opus set_bitrate failed: {err}");
            }
            let mut decoder = match Decoder::new(SampleRate::Hz48000, Channels::Mono) {
                Ok(d) => d,
                Err(err) => {
                    tracing::error!("opus decoder init failed: {err}");
                    return;
                }
            };

            let mut opus_buf = vec![0u8; 4000];
            let mut pcm_out = vec![0i16; FRAME_SAMPLES * 6];

            while !quit.load(Ordering::Relaxed) {
                // 1) mic frames → encode → outbox
                match frame_rx.recv_timeout(std::time::Duration::from_millis(50)) {
                    Ok(frame) => {
                        if frame.len() == FRAME_SAMPLES {
                            let pcm_in: Vec<i16> = frame
                                .iter()
                                .map(|&s| (s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16)
                                .collect();

                            match encoder.encode(&pcm_in, &mut opus_buf) {
                                Ok(n) => {
                                    {
                                        let mut st = stats.lock().unwrap();
                                        st.frames_encoded += 1;
                                        st.last_opus_bytes = n;
                                    }
                                    // Send only if not muted and PTT is held
                                    let allow_send = !settings.is_muted() && settings.is_ptt();
                                    if allow_send {
                                        outbox.push(opus_buf[..n].to_vec());
                                    }
                                    // Local monitor
                                    if settings.is_local_monitor() {
                                        match decoder.decode(
                                            Some(&opus_buf[..n]),
                                            &mut pcm_out,
                                            false,
                                        ) {
                                            Ok(decoded) => {
                                                stats.lock().unwrap().frames_decoded_local += 1;
                                                let f32_out: Vec<f32> = pcm_out[..decoded]
                                                    .iter()
                                                    .map(|&s| s as f32 / i16::MAX as f32)
                                                    .collect();
                                                push_output_samples(&output_queue, &f32_out);
                                            }
                                            Err(err) => {
                                                stats.lock().unwrap().decode_errors += 1;
                                                tracing::debug!("local decode error: {err}");
                                            }
                                        }
                                    }
                                }
                                Err(err) => {
                                    stats.lock().unwrap().encode_errors += 1;
                                    tracing::debug!("opus encode error: {err}");
                                }
                            }
                        }
                    }
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                    Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
                }

                // 2) remote frames from inbox → decode → output
                if !settings.is_muted() {
                    let frames = inbox.lock().unwrap().pop_all();
                    for (_player_id, payload) in frames {
                        match decoder.decode(Some(&payload[..]), &mut pcm_out, false) {
                            Ok(decoded) => {
                                stats.lock().unwrap().frames_decoded_remote += 1;
                                let f32_out: Vec<f32> = pcm_out[..decoded]
                                    .iter()
                                    .map(|&s| s as f32 / i16::MAX as f32)
                                    .collect();
                                push_output_samples(&output_queue, &f32_out);
                            }
                            Err(err) => {
                                stats.lock().unwrap().decode_errors += 1;
                                tracing::debug!("remote decode error: {err}");
                            }
                        }
                    }
                }
            }

            tracing::info!("opus worker stopped");
        })
        .expect("spawn opus worker")
}

// ============================================================
// Helpers
// ============================================================
fn resample_linear(input: &[f32], from_rate: usize, to_rate: usize) -> Vec<f32> {
    if input.is_empty() || from_rate == to_rate {
        return input.to_vec();
    }
    let ratio = to_rate as f64 / from_rate as f64;
    let out_len = ((input.len() as f64) * ratio).round() as usize;
    let mut out = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let src = i as f64 / ratio;
        let idx = src.floor() as usize;
        let frac = (src - idx as f64) as f32;
        let a = input.get(idx).copied().unwrap_or(0.0);
        let b = input.get(idx + 1).copied().unwrap_or(a);
        out.push(a + (b - a) * frac);
    }
    out
}
