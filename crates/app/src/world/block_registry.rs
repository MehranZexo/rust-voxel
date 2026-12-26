// stub
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Block {
    Air = 0,
    Grass,
    Dirt,
    Stone,
    Sand,
    Wood,
    Leaf,
    Water,
}

pub struct BlockDef {
    pub name: &'static str,
    pub solid: bool,
    pub transparent: bool,
    pub faces: [u8; 6], // +X, -X, +Y, -Y, +Z, -Z
}

pub const TILE_COUNT: u32 = 9;

pub const TILE_GRASS_TOP: u8 = 0;
pub const TILE_GRASS_SIDE: u8 = 1;
pub const TILE_DIRT: u8 = 2;
pub const TILE_STONE: u8 = 3;
pub const TILE_SAND: u8 = 4;
pub const TILE_WOOD_SIDE: u8 = 5;
pub const TILE_WOOD_TOP: u8 = 6;
pub const TILE_LEAF: u8 = 7;
pub const TILE_WATER: u8 = 8;

pub fn def(b: Block) -> &'static BlockDef {
    match b {
        Block::Air => &AIR,
        Block::Grass => &GRASS,
        Block::Dirt => &DIRT,
        Block::Stone => &STONE,
        Block::Sand => &SAND,
        Block::Wood => &WOOD,
        Block::Leaf => &LEAF,
        Block::Water => &WATER,
    }
}

pub static AIR: BlockDef = BlockDef {
    name: "air",
    solid: false,
    transparent: true,
    faces: [0; 6],
};

pub static GRASS: BlockDef = BlockDef {
    name: "grass",
    solid: true,
    transparent: false,
    faces: [
        TILE_GRASS_SIDE,
        TILE_GRASS_SIDE,
        TILE_GRASS_TOP,
        TILE_DIRT,
        TILE_GRASS_SIDE,
        TILE_GRASS_SIDE,
    ],
};

pub static DIRT: BlockDef = BlockDef {
    name: "dirt",
    solid: true,
    transparent: false,
    faces: [TILE_DIRT; 6],
};

pub static STONE: BlockDef = BlockDef {
    name: "stone",
    solid: true,
    transparent: false,
    faces: [TILE_STONE; 6],
};

pub static SAND: BlockDef = BlockDef {
    name: "sand",
    solid: true,
    transparent: false,
    faces: [TILE_SAND; 6],
};

pub static WOOD: BlockDef = BlockDef {
    name: "wood",
    solid: true,
    transparent: false,
    faces: [
        TILE_WOOD_SIDE,
        TILE_WOOD_SIDE,
        TILE_WOOD_TOP,
        TILE_WOOD_TOP,
        TILE_WOOD_SIDE,
        TILE_WOOD_SIDE,
    ],
};

pub static LEAF: BlockDef = BlockDef {
    name: "leaf",
    solid: true,
    transparent: false,
    faces: [TILE_LEAF; 6],
};

pub static WATER: BlockDef = BlockDef {
    name: "water",
    solid: false,
    transparent: true,
    faces: [TILE_WATER; 6],
};
