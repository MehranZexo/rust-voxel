# Rust Voxel

A multiplayer voxel sandbox written in pure Rust — procedural infinite worlds, greedy-meshed
rendering with a day/night sky, UDP multiplayer, and real-time Opus voice chat.

Built with **wgpu 22**, **winit 0.30**, **egui 0.29**, **cpal + audiopus**, and a custom
binary UDP protocol. No game engine, no assets: every texture, sound path, and structure
is generated in code.

---

## ✨ Features

### World & Rendering
- **Infinite procedural terrain** — 5 biomes (Plains, Forest, Desert, Snow, Highlands)
  driven by layered OpenSimplex noise (terrain, climate, moisture, crystal veins).
- **Structures** — oak trees, snow pines, buried desert ruins, underground crystal ore.
- **Greedy meshing** with per-vertex **ambient occlusion** and **distance LOD**
  (stride 1×1 / 2×2 / 4×4) for far chunks.
- **Procedural sky shader** — full day/night cycle (~2 min), sun & moon discs with glow,
  world-anchored twinkling stars, height-based horizon/zenith gradient.
- **Transparent water** rendered in a separate depth-sorted pass (far → near).
- **Block outline** highlight via a dedicated line-list pass.
- **Resolution scaling** — render the scene at 50–100% and upscale in a final pass.
- **Persistent GPU buffers** with power-of-two capacity growth (no per-frame reallocs).
- **Weather system** — deterministic rain/snow voxel particles that cycle every 75 s.

### Gameplay
- AABB physics: walk, sprint, jump, crouch, swim, fall reset.
- Block **break (hold LMB, timed)** and **place (RMB)** with voxel raycasting.
- 9-slot hotbar + 27-slot backpack inventory with slot swapping.
- **Minecraft-compatible 64×64 PNG skins**, uploaded to the texture atlas with a live
  egui preview; third-person view (F5) and remote players use the humanoid skin model.
- **Wildlife** — procedural quadrupeds with wander/flee AI, gait animation, and network sync.
- Persistent world saves (`world.dat`, edit-diff format) and settings (`settings.toml`).

### Multiplayer & Voice
- **UDP client/server** with a host-authoritative relay session.
- Synced: transforms (20 Hz), block edits, entity states, chat, world seed handshake.
- Guests keep a **backup of their own world** and restore it on disconnect.
- **Real-time voice chat**: cpal capture → mono mix → 48 kHz resample → 20 ms Opus frames
  (24 kbps) → push-to-talk send → per-peer **jitter buffer** → playback queue.
- Local monitor and mute toggles; connection-lost detection with UI notice.

### UI (egui)
- Neon-styled pause menu with graphics presets (Low / Medium / High), render-distance and
  resolution-scale sliders, VSync toggle, host/join forms.
- Debug panel (F1): FPS, position, audio device enumeration, capture RMS/peak meter,
  Opus encode/decode statistics.
- HUD: crosshair, breaking progress bar, chat box, player list, hotbar.

---

## 🧰 Requirements

| Requirement | Notes |
|---|---|
| Rust | Stable, edition 2021 |
| Graphics | Any wgpu backend: Vulkan / DX12 / Metal |
| Audio | cpal backend (WASAPI, ALSA, CoreAudio) — mic optional |
| Opus | Provided by `audiopus`; on Linux ensure `pkg-config` + a C toolchain are available |

---

## 🚀 Quick Start

```bash
git clone <your-repo-url>
cd rust-voxel
cargo run -p app