pub mod debug;
pub mod game_settings;
pub mod hud;
pub mod inventory;
pub mod menu;
pub mod pause;
pub mod settings_sections;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MenuScreen {
    Main,
    Worlds,
    Settings,
    GameSettings,
    Playing,
}

pub struct HudState<'a> {
    pub selected_block: &'a str,
    pub blocks: &'a [&'a str],
    pub selected_slot: usize,
    pub inventory_open: bool,
    pub backpack: &'a [Option<&'a str>],
    pub equipment: &'a crate::gameplay::inventory::Equipment,
    pub skin_preview: Option<egui::TextureId>,
    pub on_ground: bool,
    pub player_pos: glam::Vec3,
    pub breaking_progress: Option<f32>,
    pub chat_open: bool,
    pub chat_messages: &'a [String],
    pub connection_lost: bool,
    pub player_ids: &'a [u32],
    pub menu: MenuScreen,
    pub worlds: &'a [crate::gameplay::worlds::WorldEntry],
    pub active_world: Option<&'a str>,
    pub health: f32,
    pub hunger: f32,
    pub game_mode: &'a str,
    pub sensitivity: f32,
    pub third_person: bool,
    pub selected_input: &'a str,
    pub selected_output: &'a str,
    pub audio: Option<&'a crate::engine::audio::AudioInfo>,
    pub capture: Option<&'a crate::engine::audio::CaptureStats>,
    pub voice_stats: Option<&'a crate::engine::audio::VoiceStats>,
    pub ptt_active: bool,
    pub muted: bool,
    pub local_monitor: bool,
    pub debug_visible: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum UiAction {
    None,
    Resume,
    Exit,
    SelectSlot(usize),
    SetRenderDistance(i32),
    ToggleVsync,
    SetResolutionScale(f32),
    SetPreset(u8),
    Host,
    Join(String),
    SendChat(String),
    CloseInventory,
    SwapInventorySlot(usize),
    SwapEquipmentSlot(crate::gameplay::inventory::EquipmentSlot),
    SetPlayerSkin(String),
    ToggleMonitor,
    ToggleMute,
    OpenWorlds,
    OpenSettings,
    OpenGameSettings,
    CloseSettings,
    BackToMain,
    PlayWorld(String),
    CreateWorld(String, u32),
    DeleteWorld(String),
    SetSensitivity(f32),
    ToggleThirdPerson,
    SelectInputDevice(String),
    SelectOutputDevice(String),
}
