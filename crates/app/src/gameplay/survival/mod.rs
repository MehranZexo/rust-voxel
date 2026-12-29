mod modes;
mod stats;

pub use modes::GameMode;
pub use stats::{DamageSource, SurvivalStats, MAX_HEALTH, MAX_HUNGER};

use crate::gameplay::player::PlayerController;
use glam::Vec3;

/// شبیه‌ساز بقا: گرسنگی، بازسازی، آسیب سقوط/گرسنگی/خلاء، مرگ و respawn.
/// کاملاً سمت CPU و فقط یک بار در فریم صدا زده می‌شود؛ هزینهٔ رندر صفر.
pub struct SurvivalSystem {
    pub stats: SurvivalStats,
    pub respawn_point: Vec3,
}

impl SurvivalSystem {
    pub fn new() -> Self {
        Self {
            stats: SurvivalStats::new(),
            respawn_point: Vec3::new(7.5, 20.0, 30.0),
        }
    }

    pub fn tick(
        &mut self,
        player: &mut PlayerController,
        dt: f32,
        mode: GameMode,
        moved: f32,
        jumped: bool,
    ) {
        if self.stats.dead {
            self.stats.death_timer += dt;
            if self.stats.death_timer >= 3.0 {
                self.respawn(player);
            }
            return;
        }

        if player.pos.y < -24.0 {
            if mode.takes_damage() {
                self.stats.hurt(MAX_HEALTH, DamageSource::Void);
            } else {
                player.pos = self.respawn_point;
                player.vel = Vec3::ZERO;
            }
            if self.stats.dead {
                return;
            }
        }

        if !mode.takes_damage() {
            self.stats.health = MAX_HEALTH;
            self.stats.hunger = MAX_HUNGER;
            self.stats.fall_start = None;
            return;
        }

        // آسیب سقوط
        if !player.on_ground
            && player.vel.y < 0.0
            && !player.swimming
            && self.stats.fall_start.is_none()
        {
            self.stats.fall_start = Some(player.pos.y);
        }
        if player.on_ground || player.swimming {
            if let Some(start) = self.stats.fall_start.take() {
                let dist = start - player.pos.y;
                if dist > 3.5 {
                    self.stats.hurt(dist - 3.5, DamageSource::Fall);
                }
            }
        }
        if self.stats.dead {
            return;
        }

        // گرسنگی
        self.stats.exhaustion += moved * 0.012
            + if jumped && player.on_ground {
                0.25
            } else {
                0.0
            };
        while self.stats.exhaustion >= 4.0 {
            self.stats.exhaustion -= 4.0;
            if self.stats.saturation > 0.0 {
                self.stats.saturation -= 1.0;
            } else {
                self.stats.hunger = (self.stats.hunger - 1.0).max(0.0);
            }
        }

        // بازسازی سلامت
        if self.stats.health < MAX_HEALTH && self.stats.hunger >= 18.0 {
            self.stats.regen_timer += dt;
            if self.stats.regen_timer >= 4.0 {
                self.stats.regen_timer = 0.0;
                self.stats.heal(1.0);
                self.stats.exhaustion += 1.5;
            }
        } else {
            self.stats.regen_timer = 0.0;
        }

        // گرسنگی کامل
        if self.stats.hunger <= 0.0 {
            self.stats.starve_timer += dt;
            if self.stats.starve_timer >= 4.0 {
                self.stats.starve_timer = 0.0;
                self.stats.hurt(1.0, DamageSource::Starvation);
            }
        } else {
            self.stats.starve_timer = 0.0;
        }
    }

    pub fn respawn(&mut self, player: &mut PlayerController) {
        self.stats = SurvivalStats::new();
        player.pos = self.respawn_point;
        player.vel = Vec3::ZERO;
    }
}
