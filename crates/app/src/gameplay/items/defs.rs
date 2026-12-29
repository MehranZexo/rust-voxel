use crate::world::block::Block;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ToolKind {
    Pickaxe,
    Axe,
    Shovel,
    Sword,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum ToolTier {
    Wood,
    Stone,
    Iron,
    Crystal,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Tool {
    pub kind: ToolKind,
    pub tier: ToolTier,
}

impl ToolTier {
    pub fn speed(&self) -> f32 {
        match self {
            ToolTier::Wood => 2.0,
            ToolTier::Stone => 4.0,
            ToolTier::Iron => 6.0,
            ToolTier::Crystal => 9.0,
        }
    }
}

pub fn tool_for_block(block: Block) -> Option<ToolKind> {
    match block {
        Block::Stone | Block::Crystal | Block::Sandstone => Some(ToolKind::Pickaxe),
        Block::Wood | Block::Leaf => Some(ToolKind::Axe),
        Block::Sand | Block::Snow | Block::Dirt | Block::Grass => Some(ToolKind::Shovel),
        _ => None,
    }
}
