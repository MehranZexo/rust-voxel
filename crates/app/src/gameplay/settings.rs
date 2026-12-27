use std::fs;
use std::io;
use std::path::Path;

#[derive(Clone, Copy)]
pub struct Settings {
    pub render_distance: i32,
    pub vsync: bool,
    pub resolution_scale: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            render_distance: 4,
            vsync: true,
            resolution_scale: 1.0,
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
                _ => {}
            }
        }
        settings
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        fs::write(
            path,
            format!(
                "render_distance = {}\nvsync = {}\nresolution_scale = {:.2}\n",
                self.render_distance, self.vsync, self.resolution_scale
            ),
        )
    }
}
