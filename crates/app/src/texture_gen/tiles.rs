// Small, deterministic pixel-art tiles. The saturated palettes and clustered highlights
// give the world a bright fantasy voxel look while keeping the atlas fully procedural.
fn hash(mut x: u64) -> u64 {
    x ^= x >> 30;
    x = x.wrapping_mul(0xbf58476d1ce4e5b9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

fn noise(x: u32, y: u32, seed: u64) -> u8 {
    (hash(seed ^ (x as u64) ^ ((y as u64) << 16)) & 0xff) as u8
}

fn px(buf: &mut [u8], x: u32, y: u32, rgb: [u8; 3]) {
    let i = ((y * 16 + x) * 4) as usize;
    buf[i..i + 3].copy_from_slice(&rgb);
    buf[i + 3] = 255;
}

fn shade(c: [u8; 3], amount: i16) -> [u8; 3] {
    c.map(|v| (v as i16 + amount).clamp(0, 255) as u8)
}

fn clustered_tile(base: [u8; 3], seed: u64, amount: i16) -> [u8; 1024] {
    let mut out = [0u8; 1024];
    for y in 0..16 {
        for x in 0..16 {
            // Two scales of variation create chunky painted facets instead of static.
            let broad = (noise(x / 3, y / 3, seed) as i16 - 128) / 5;
            let fine = (noise(x, y, seed ^ 0x9e37) as i16 - 128) / 15;
            let edge = if x == 0 || y == 0 {
                8
            } else if x == 15 || y == 15 {
                -10
            } else {
                0
            };
            px(
                &mut out,
                x,
                y,
                shade(base, (broad + fine + edge).clamp(-amount, amount)),
            );
        }
    }
    out
}

pub fn gen_grass_top() -> [u8; 1024] {
    let mut out = clustered_tile([62, 190, 83], 0x101, 25);
    // Leaf-like flecks in bright lime and deep emerald.
    for y in 0..16 {
        for x in 0..16 {
            let n = noise(x, y, 0x51a7);
            if n > 232 {
                px(&mut out, x, y, [137, 224, 83]);
            } else if n < 20 {
                px(&mut out, x, y, [35, 133, 69]);
            }
        }
    }
    out
}

pub fn gen_dirt() -> [u8; 1024] {
    let mut out = clustered_tile([151, 91, 57], 0x202, 24);
    for y in 0..16 {
        for x in 0..16 {
            let n = noise(x, y, 0xd17);
            if n > 238 {
                px(&mut out, x, y, [213, 143, 82]);
            } else if n < 16 {
                px(&mut out, x, y, [103, 59, 48]);
            }
        }
    }
    out
}

pub fn gen_grass_side() -> [u8; 1024] {
    let mut out = gen_dirt();
    for y in 0..5 {
        for x in 0..16 {
            let n = noise(x, y, 0x101);
            let fringe = (x * 7 + noise(x, 2, 0xabc) as u32 % 4) % 13;
            if y < 3 || y == 3 && fringe < 8 {
                let c = if n > 220 {
                    [119, 220, 78]
                } else {
                    [52, 166, 73]
                };
                px(&mut out, x, y, c);
            }
        }
    }
    out
}

pub fn gen_stone() -> [u8; 1024] {
    let mut out = clustered_tile([126, 139, 157], 0x303, 24);
    for y in 0..16 {
        for x in 0..16 {
            let n = noise(x / 2, y / 2, 0x5a0e);
            if n > 240 {
                px(&mut out, x, y, [201, 210, 220]);
            } else if n < 14 {
                px(&mut out, x, y, [77, 91, 112]);
            }
        }
    }
    out
}

pub fn gen_sand() -> [u8; 1024] {
    let mut out = clustered_tile([238, 201, 115], 0x404, 20);
    for y in 0..16 {
        for x in 0..16 {
            let n = noise(x, y, 0x5a4d);
            if n > 240 {
                px(&mut out, x, y, [255, 231, 155]);
            } else if n < 16 {
                px(&mut out, x, y, [195, 153, 83]);
            }
        }
    }
    out
}

pub fn gen_wood_side() -> [u8; 1024] {
    let mut out = [0u8; 1024];
    for y in 0..16 {
        for x in 0..16 {
            let band = if x % 5 == 0 {
                -24
            } else if x % 5 == 1 {
                18
            } else {
                0
            };
            let wobble = (noise(x, y / 3, 0x505) as i16 - 128) / 12;
            px(&mut out, x, y, shade([164, 101, 58], band + wobble));
        }
    }
    // Bright vertical grain marks.
    for (x, y) in [(3, 2), (4, 2), (10, 5), (11, 5), (7, 11), (8, 11), (13, 14)] {
        px(&mut out, x, y, [231, 164, 89]);
    }
    out
}

pub fn gen_wood_top() -> [u8; 1024] {
    let mut out = [0u8; 1024];
    for y in 0..16 {
        for x in 0..16 {
            let dx = x as i32 - 7;
            let dy = y as i32 - 7;
            let d = dx * dx + dy * dy;
            let ring = if d < 7 {
                24
            } else if d < 30 {
                -5
            } else if d < 65 {
                18
            } else {
                -12
            };
            let fleck = (noise(x, y, 0x706) as i16 - 128) / 18;
            px(&mut out, x, y, shade([170, 111, 63], ring + fleck));
        }
    }
    px(&mut out, 7, 7, [244, 186, 103]);
    out
}

pub fn gen_leaf() -> [u8; 1024] {
    let mut out = clustered_tile([47, 165, 91], 0x707, 30);
    for y in 0..16 {
        for x in 0..16 {
            if noise(x, y, 0x1eaf) > 226 {
                px(&mut out, x, y, [132, 220, 102]);
            } else if noise(x, y, 0x1eaf) < 18 {
                px(&mut out, x, y, [27, 112, 82]);
            }
        }
    }
    out
}

pub fn gen_water() -> [u8; 1024] {
    let mut out = clustered_tile([42, 165, 225], 0x808, 21);
    for y in 0..16 {
        for x in 0..16 {
            let stripe = (x + (y / 4) * 3) % 9;
            if stripe == 1 || stripe == 2 {
                px(&mut out, x, y, [112, 220, 247]);
            } else if noise(x, y, 0x80ff) < 12 {
                px(&mut out, x, y, [24, 105, 202]);
            }
        }
    }
    out
}

pub fn gen_snow() -> [u8; 1024] {
    let mut out = clustered_tile([217, 235, 255], 0x901, 22);
    for y in 0..16 {
        for x in 0..16 {
            if noise(x, y, 0x902) > 238 {
                px(&mut out, x, y, [255, 255, 255]);
            } else if noise(x, y, 0x903) < 18 {
                px(&mut out, x, y, [145, 190, 233]);
            }
        }
    }
    out
}

pub fn gen_sandstone() -> [u8; 1024] {
    let mut out = clustered_tile([194, 119, 70], 0xa01, 19);
    for y in 0..16 {
        for x in 0..16 {
            if y % 5 == 0 {
                px(&mut out, x, y, [220, 158, 96]);
            }
            if noise(x, y, 0xa02) < 10 {
                px(&mut out, x, y, [133, 77, 57]);
            }
        }
    }
    out
}

pub fn gen_crystal() -> [u8; 1024] {
    let mut out = clustered_tile([61, 190, 233], 0xb01, 20);
    for y in 0..16 {
        for x in 0..16 {
            let diagonal = (x + y * 2) % 11;
            if diagonal < 2 {
                px(&mut out, x, y, [175, 250, 255]);
            } else if diagonal == 5 {
                px(&mut out, x, y, [35, 112, 206]);
            }
        }
    }
    out
}
