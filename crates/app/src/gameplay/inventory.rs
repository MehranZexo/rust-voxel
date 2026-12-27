use crate::world::block::Block;

pub const SLOT_COUNT: usize = 9;

#[derive(Clone)]
pub struct Inventory {
    pub slots: [Block; SLOT_COUNT],
    pub backpack: [Option<Block>; 27],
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
}
