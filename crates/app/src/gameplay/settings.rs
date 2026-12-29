use std::fs;
use std::io;
use std::path::Path;

#[derive(Clone)]
pub struct Settings {
    pub render_distance: i32,
    pub vsync: bool,
    pub resolution_scale: f32,
    pub sensitivity: f32,
    pub muted: bool,
    pub local_monitor: bool,
    pub input_device: String,
    pub output_device: String,
    pub autosave_secs: f32,
    pub game_mode: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            render_distance: 4,
            vsync: true,
            resolution_scale: 1.0,
            sensitivity: 0.0025,
            muted: false,
            local_monitor: false,
            input_device: String::new(),
            output_device: String::new(),
            autosave_secs: 60.0,
            game_mode: "Survival".to_owned(),
        }
    }
}

impl Settings {
    pub fn load(path: &Path) -> Self {
        let Ok(text) = fs::read_to_string(path) else {
            return Self::default();
        };
        let mut settings = Self::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let value = value.trim();
            match key.trim() {
                "render_distance" => {
                    if let Ok(v) = value.parse::<i32>() {
                        settings.render_distance = v.clamp(2, 12);
                    }
                }
                "vsync" => {
                    if let Ok(v) = value.parse::<bool>() {
                        settings.vsync = v;
                    }
                }
                "resolution_scale" => {
                    if let Ok(v) = value.parse::<f32>() {
                        settings.resolution_scale = v.clamp(0.5, 1.0);
                    }
                }
                "sensitivity" => {
                    if let Ok(v) = value.parse::<f32>() {
                        settings.sensitivity = v.clamp(0.0005, 0.008);
                    }
                }
                "muted" => {
                    if let Ok(v) = value.parse::<bool>() {
                        settings.muted = v;
                    }
                }
                "local_monitor" => {
                    if let Ok(v) = value.parse::<bool>() {
                        settings.local_monitor = v;
                    }
                }
                "input_device" => settings.input_device = value.trim_matches('"').to_string(),
                "output_device" => settings.output_device = value.trim_matches('"').to_string(),
                "autosave_secs" => {
                    if let Ok(v) = value.parse::<f32>() {
                        settings.autosave_secs = v.clamp(5.0, 600.0);
                    }
                }
                "game_mode" => settings.game_mode = value.trim_matches('"').to_string(),
                _ => {}
            }
        }
        settings
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        fs::write(
            path,
            format!(
                "render_distance = {}\nvsync = {}\nresolution_scale = {:.2}\nsensitivity = {:.4}\nmuted = {}\nlocal_monitor = {}\ninput_device = \"{}\"\noutput_device = \"{}\"\nautosave_secs = {:.0}\ngame_mode = \"{}\"\n",
                self.render_distance,
                self.vsync,
                self.resolution_scale,
                self.sensitivity,
                self.muted,
                self.local_monitor,
                self.input_device,
                self.output_device,
                self.autosave_secs,
                self.game_mode
            ),
        )
    }
}
