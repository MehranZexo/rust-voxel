pub fn desired_lod(dist_sq: i32) -> u8 {
    if dist_sq < 16 {
        0
    } else if dist_sq < 64 {
        1
    } else {
        2
    }
}
