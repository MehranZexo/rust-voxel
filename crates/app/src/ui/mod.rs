pub mod debug;
pub mod hud;
pub mod inventory;
pub mod pause;

pub struct HudState<'a> {
    pub selected_block: &'a str,
    pub blocks: &'a [&'a str],
    pub selected_slot: usize,
    pub inventory_open: bool,
    pub backpack: &'a [Option<&'a str>],
    pub skin_preview: Option<egui::TextureId>,
    pub on_ground: bool,
    pub player_pos: glam::Vec3,
    pub breaking_progress: Option<f32>,
    pub chat_open: bool,
    pub chat_messages: &'a [String],
    pub connection_lost: bool,
    pub player_ids: &'a [u32],
    pub main_menu: bool,
    pub audio: Option<&'a crate::engine::audio::AudioInfo>,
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
    SetPlayerSkin(String),
}
