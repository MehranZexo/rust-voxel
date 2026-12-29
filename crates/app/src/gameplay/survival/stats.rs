pub const MAX_HEALTH: f32 = 20.0;
pub const MAX_HUNGER: f32 = 20.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DamageSource {
    Fall,
    Starvation,
    Mob,
    Void,
}

#[derive(Clone)]
pub struct SurvivalStats {
    pub health: f32,
    pub hunger: f32,
    pub saturation: f32,
    pub exhaustion: f32,
    pub regen_timer: f32,
    pub starve_timer: f32,
    pub fall_start: Option<f32>,
    pub dead: bool,
    pub death_timer: f32,
}

impl SurvivalStats {
    pub fn new() -> Self {
        Self {
            health: MAX_HEALTH,
            hunger: MAX_HUNGER,
            saturation: 5.0,
            exhaustion: 0.0,
            regen_timer: 0.0,
            starve_timer: 0.0,
            fall_start: None,
            dead: false,
            death_timer: 0.0,
        }
    }

    pub fn hurt(&mut self, amount: f32, _source: DamageSource) {
        if self.dead || amount <= 0.0 {
            return;
        }
        self.health = (self.health - amount).max(0.0);
        if self.health == 0.0 {
            self.dead = true;
            self.death_timer = 0.0;
        }
    }

    pub fn heal(&mut self, amount: f32) {
        self.health = (self.health + amount).min(MAX_HEALTH);
    }
}
