mod def;
pub use def::*;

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
    Snow,
    Sandstone,
    Crystal,
}
