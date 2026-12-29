#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameMode {
    Survival,
    Creative,
    Adventure,
}

impl GameMode {
    pub fn from_name(name: &str) -> Self {
        match name.trim().to_ascii_lowercase().as_str() {
            "creative" => GameMode::Creative,
            "adventure" => GameMode::Adventure,
            _ => GameMode::Survival,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            GameMode::Survival => "Survival",
            GameMode::Creative => "Creative",
            GameMode::Adventure => "Adventure",
        }
    }

    pub fn can_break(&self) -> bool {
        !matches!(self, GameMode::Adventure)
    }

    pub fn instant_break(&self) -> bool {
        matches!(self, GameMode::Creative)
    }

    pub fn takes_damage(&self) -> bool {
        matches!(self, GameMode::Survival)
    }
}
