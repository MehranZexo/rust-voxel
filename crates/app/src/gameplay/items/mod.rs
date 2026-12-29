pub mod defs;

#[allow(unused_imports)]
pub use defs::{Tool, ToolKind, ToolTier};

use super::inventory::Inventory;
use super::survival::GameMode;
use crate::world::block::Block;

/// ضریب پایهٔ تبدیل سختی بلاک به زمان شکستن (بر حسب ثانیه).
const BASE_BREAK_MULTIPLIER: f32 = 1.35;

/// حداقل زمان شکستن هر بلاک تا مقدار صفر مطلق نشود (باعث می‌شود
/// انیمیشن breaking_indicator فرصت نمایش داشته باشد).
const MIN_BREAK_TIME: f32 = 0.05;

/// سرعت شکستن بدون ابزار (ضریب پیش‌فرض).
const HAND_SPEED: f32 = 1.0;

/// سختی هر بلاک — هرچه بیشتر، زمان شکستن طولانی‌تر.
/// بلاک‌های غیرجامد (`Air`/`Water`) سختی صفر دارند چون raycast هرگز
/// آن‌ها را به‌عنوان هدف برنمی‌گرداند.
pub fn block_hardness(block: Block) -> f32 {
    match block {
        Block::Air | Block::Water => 0.0,
        Block::Leaf => 0.2,
        Block::Snow => 0.3,
        Block::Dirt | Block::Sand => 0.5,
        Block::Grass => 0.6,
        Block::Wood => 1.0,
        Block::Sandstone => 1.2,
        Block::Stone => 1.5,
        Block::Crystal => 2.5,
    }
}

/// آیا این بلاک در حالت بازی داده‌شده قابل شکستن است؟
#[inline]
pub fn is_breakable(block: Block, mode: GameMode) -> bool {
    if !mode.can_break() {
        return false;
    }
    block_hardness(block) > 0.0
}

/// زمان لازم برای شکستن یک بلاک با یک ابزار مشخص.
///
/// - در `Adventure` همیشه `INFINITY` برمی‌گرداند (غیرقابل شکستن).
/// - در `Creative` همیشه `0.0` برمی‌گرداند (شکنش آنی).
/// - ابزار منطبق روی بلاک، سرعت را چند برابر می‌کند؛ در غیر این صورت
///   سرعت دست خالی (`1.0`) استفاده می‌شود.
pub fn break_seconds(block: Block, tool: Option<&Tool>, mode: GameMode) -> f32 {
    if !mode.can_break() {
        return f32::INFINITY;
    }
    if mode.instant_break() {
        return 0.0;
    }
    let hardness = block_hardness(block);
    if hardness <= 0.0 {
        return 0.0;
    }
    let matching_tool = match tool {
        Some(t) => defs::tool_for_block(block) == Some(t.kind),
        None => false,
    };
    let speed = if matching_tool {
        // unwrap امن است چون `matching_tool == true` یعنی tool Some بوده
        tool.unwrap().tier.speed()
    } else {
        HAND_SPEED
    };
    (hardness * BASE_BREAK_MULTIPLIER / speed).max(MIN_BREAK_TIME)
}

/// نسخهٔ convenience که ابزار فعلی اسلات انتخاب‌شدهٔ inventory را در نظر
/// می‌گیرد. این تابع از `app_simulation` صدا زده می‌شود تا شکستن بلاک
/// به ابزار در دست بازیکن حساس باشد (مثلاً کلنگ Stone سریع‌تر از دست خالی
/// سنگ را بکند).
pub fn effective_break_seconds(block: Block, inventory: &Inventory, mode: GameMode) -> f32 {
    let tool = inventory.current_tool();
    break_seconds(block, tool.as_ref(), mode)
}
