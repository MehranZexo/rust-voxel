pub mod tiles;
use crate::world::block::TILE_COUNT;

pub fn build_tile_array() -> Vec<u8> {
    let mut all = Vec::with_capacity(TILE_COUNT as usize * 1024);
    all.extend_from_slice(&tiles::gen_grass_top());
    all.extend_from_slice(&tiles::gen_grass_side());
    all.extend_from_slice(&tiles::gen_dirt());
    all.extend_from_slice(&tiles::gen_stone());
    all.extend_from_slice(&tiles::gen_sand());
    all.extend_from_slice(&tiles::gen_wood_side());
    all.extend_from_slice(&tiles::gen_wood_top());
    all.extend_from_slice(&tiles::gen_leaf());
    all.extend_from_slice(&tiles::gen_water());
    all.extend_from_slice(&tiles::gen_snow());
    all.extend_from_slice(&tiles::gen_sandstone());
    all.extend_from_slice(&tiles::gen_crystal());
    all
}
