use crate::world::block::Block;

pub const SLOT_COUNT: usize = 9;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EquipmentSlot {
    Helmet,
    Armor,
    Leggings,
    LeftHand,
    RightHand,
}

#[derive(Clone, Default)]
pub struct Equipment {
    pub helmet: Option<Block>,
    pub armor: Option<Block>,
    pub leggings: Option<Block>,
    pub left_hand: Option<Block>,
    pub right_hand: Option<Block>,
}

#[derive(Clone)]
pub struct Inventory {
    pub slots: [Block; SLOT_COUNT],
    pub backpack: [Option<Block>; 27],
    pub equipment: Equipment,
    pub selected: usize,
}

impl Default for Inventory {
    fn default() -> Self {
        Self {
            slots: [
                Block::Grass,
                Block::Dirt,
                Block::Stone,
                Block::Sand,
                Block::Wood,
                Block::Leaf,
                Block::Water,
                Block::Snow,
                Block::Crystal,
            ],
            backpack: [
                Some(Block::Grass),
                Some(Block::Dirt),
                Some(Block::Stone),
                Some(Block::Sand),
                Some(Block::Wood),
                Some(Block::Leaf),
                Some(Block::Water),
                Some(Block::Snow),
                Some(Block::Sandstone),
                Some(Block::Crystal),
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
            ],
            equipment: Equipment::default(),
            selected: 0,
        }
    }
}

impl Inventory {
    pub fn select(&mut self, slot: usize) {
        if slot < SLOT_COUNT {
            self.selected = slot;
        }
    }

    pub fn cycle(&mut self, steps: i32) {
        self.selected = (self.selected as i32 - steps).rem_euclid(SLOT_COUNT as i32) as usize;
    }

    pub fn selected_block(&self) -> Block {
        self.slots[self.selected]
    }

    pub fn swap_backpack_slot(&mut self, index: usize) {
        let Some(slot) = self.backpack.get_mut(index) else {
            return;
        };
        if let Some(block) = slot.take() {
            *slot = Some(self.slots[self.selected]);
            self.slots[self.selected] = block;
        }
    }

    pub fn swap_equipment_slot(&mut self, slot: EquipmentSlot) {
        let current_block = self.slots[self.selected];
        match slot {
            EquipmentSlot::Helmet => {
                if let Some(equipped) = self.equipment.helmet.take() {
                    self.slots[self.selected] = equipped;
                }
                self.equipment.helmet = Some(current_block);
            }
            EquipmentSlot::Armor => {
                if let Some(equipped) = self.equipment.armor.take() {
                    self.slots[self.selected] = equipped;
                }
                self.equipment.armor = Some(current_block);
            }
            EquipmentSlot::Leggings => {
                if let Some(equipped) = self.equipment.leggings.take() {
                    self.slots[self.selected] = equipped;
                }
                self.equipment.leggings = Some(current_block);
            }
            EquipmentSlot::LeftHand => {
                if let Some(equipped) = self.equipment.left_hand.take() {
                    self.slots[self.selected] = equipped;
                }
                self.equipment.left_hand = Some(current_block);
            }
            EquipmentSlot::RightHand => {
                if let Some(equipped) = self.equipment.right_hand.take() {
                    self.slots[self.selected] = equipped;
                }
                self.equipment.right_hand = Some(current_block);
            }
        }
    }
    /// اگر بلاک اسلات انتخاب‌شده یک ابزار باشد (در آینده)، آن را برمی‌گرداند.
    /// فعلاً که inventory فقط بلاک دارد، همیشه `None` است؛ اما signature
    /// آمادهٔ اضافه شدن `Tool` در قدم بعدی (crafting/abzar) است.
    pub fn current_tool(&self) -> Option<crate::gameplay::items::Tool> {
        // TODO(step2-tools): وقتی بلاک‌ها با ابزارها ترکیب شدند،
        // اینجا باید Tool مربوط به `self.slots[self.selected]` را برگرداند.
        None
    }
}
