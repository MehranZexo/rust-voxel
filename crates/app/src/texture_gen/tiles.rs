// stub
fn hash(mut x: u64) -> u64 {
    x ^= x >> 30;
    x = x.wrapping_mul(0xbf58476d1ce4e5b9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94d049bb133111eb);
    x ^= x >> 31;
    x
}

fn noise(x: u32, y: u32, seed: u64) -> u8 {
    let h = hash(seed ^ (x as u64) ^ ((y as u64) << 16));
    (h & 0xFF) as u8
}

fn px(buf: &mut [u8], x: u32, y: u32, r: u8, g: u8, b: u8) {
    let i = ((y * 16 + x) * 4) as usize;
    buf[i] = r;
    buf[i + 1] = g;
    buf[i + 2] = b;
    buf[i + 3] = 255;
}

pub fn gen_grass_top() -> [u8; 1024] {
    let mut out = [0u8; 1024];
    for y in 0..16 {
        for x in 0..16 {
            let n = noise(x, y, 0x101);
            px(&mut out, x, y, 60 + n / 8, 130 + n / 6, 50 + n / 12);
        }
    }
    out
}

pub fn gen_dirt() -> [u8; 1024] {
    let mut out = [0u8; 1024];
    for y in 0..16 {
        for x in 0..16 {
            let n = noise(x, y, 0x202);
            px(&mut out, x, y, 120 + n / 8, 85 + n / 10, 55 + n / 12);
        }
    }
    out
}

pub fn gen_grass_side() -> [u8; 1024] {
    let mut out = gen_dirt();
    for y in 0..4 {
        for x in 0..16 {
            let n = noise(x, y, 0x101);
            px(&mut out, x, y, 60 + n / 8, 130 + n / 6, 50 + n / 12);
        }
    }
    out
}

pub fn gen_stone() -> [u8; 1024] {
    let mut out = [0u8; 1024];
    for y in 0..16 {
        for x in 0..16 {
            let n = noise(x, y, 0x303);
            let g = 100 + n / 6;
            px(&mut out, x, y, g, g, g);
        }
    }
    out
}

pub fn gen_sand() -> [u8; 1024] {
    let mut out = [0u8; 1024];
    for y in 0..16 {
        for x in 0..16 {
            let n = noise(x, y, 0x404);
            px(&mut out, x, y, 220 + n / 12, 205 + n / 14, 150 + n / 16);
        }
    }
    out
}

pub fn gen_wood_side() -> [u8; 1024] {
    let mut out = [0u8; 1024];
    for y in 0..16 {
        for x in 0..16 {
            let streak = if x % 3 == 0 {
                0
            } else {
                noise(x, y, 0x505) / 4
            };
            let b = 30u8.saturating_add(streak);
            px(&mut out, x, y, 100 + b / 2, 65 + b / 3, 35 + b / 4);
        }
    }
    out
}

pub fn gen_wood_top() -> [u8; 1024] {
    let mut out = [0u8; 1024];
    for y in 0..16 {
        for x in 0..16 {
            let dx = x as i32 - 8;
            let dy = y as i32 - 8;
            let r = ((dx * dx + dy * dy) as f32).sqrt() as u32;
            let ring = if r % 3 == 0 { 40 } else { 0 };
            px(
                &mut out,
                x,
                y,
                130 + ring as u8,
                90 + ring as u8,
                50 + ring as u8,
            );
        }
    }
    out
}

pub fn gen_leaf() -> [u8; 1024] {
    let mut out = [0u8; 1024];
    for y in 0..16 {
        for x in 0..16 {
            let n = noise(x, y, 0x707);
            let b = 20 + n / 10;
            px(&mut out, x, y, 30 + b / 3, 110 + b, 30 + b / 4);
        }
    }
    out
}

pub fn gen_water() -> [u8; 1024] {
    let mut out = [0u8; 1024];
    for y in 0..16 {
        for x in 0..16 {
            let n = noise(x, y, 0x808);
            px(&mut out, x, y, 60 + n / 10, 110 + n / 8, 200 + n / 8);
        }
    }
    out
}
