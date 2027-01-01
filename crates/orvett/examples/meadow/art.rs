//! Original procedural pixel stamps. All pixel coordinates use a top-left origin.
use super::*;
pub struct Canvas {
    w: i32,
    h: i32,
    data: Vec<u8>,
}
impl Canvas {
    pub fn new(w: i32, h: i32) -> Self {
        Self {
            w,
            h,
            data: vec![0; (w * h * 4) as usize],
        }
    }
    pub fn dot(&mut self, x: i32, y: i32, c: u32) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return;
        }
        let i = ((y * self.w + x) * 4) as usize;
        self.data[i..i + 4].copy_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]);
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        for j in y..y + h {
            for i in x..x + w {
                self.dot(i, j, c)
            }
        }
    }
    fn oval(&mut self, x: i32, y: i32, a: i32, b: i32, c: u32) {
        for i in -a..=a {
            for j in -b..=b {
                if i * i * b * b + j * j * a * a <= a * a * b * b {
                    self.dot(x + i, y + j, c);
                }
            }
        }
    }
    pub fn image(self) -> Texture {
        Texture::rgba(self.w as u32, self.h as u32, self.data).unwrap()
    }
}
const INK: u32 = 0x233548;
const GOLD: u32 = 0xffca4e;
const LIGHT: u32 = 0xfff4b6;
pub fn shadow() -> Texture {
    let mut c = Canvas::new(16, 6);
    c.oval(8, 3, 7, 2, 0x183a43);
    for a in c.data.iter_mut().skip(3).step_by(4) {
        *a = (*a).min(105)
    }
    c.image()
}
fn noise(x: i32, y: i32) -> i32 {
    let mut z = (x as u32).wrapping_mul(3432918353) ^ (y as u32).wrapping_mul(2246822519);
    z = (z ^ (z >> 16)).wrapping_mul(3266489917);
    ((z ^ (z >> 13)) & 65535) as i32
}
pub fn ground(map: &TileMap) -> Texture {
    let tile = |p| map.get(0, p).map_or('.', |t| t.id);
    let path = |x, y| tile((x, y)) == '+';
    let mut c = Canvas::new(WIDTH * 16, HEIGHT * 16);
    for y in 0..c.h {
        for x in 0..c.w {
            let n = noise(x, y);
            let block = noise(x / 9, y / 7);
            let wave = ((x as f32 * 0.041).sin() + (y as f32 * 0.067).cos()) * 2.;
            let mut color = [0x85c95c, 0x89cd5f, 0x80c45b, 0x91d161]
                [((wave as i32 + 5 + block % 2) / 3).clamp(0, 3) as usize];
            if n % 53 == 0 {
                color = 0xa2dc62
            }
            let dx = x / 16;
            let dy = y / 16;
            let road = path(
                (x + ((y as f32 * 0.08).sin() * 3.) as i32 + block % 3) / 16,
                (y + ((x as f32 * 0.07).sin() * 3.) as i32 + block % 3) / 16,
            );
            if road {
                color = match n % 41 {
                    0 => 0xe2ab68,
                    1 => 0xffdf94,
                    _ => 0xf3c57b,
                };
            }
            if tile((dx, dy)) == '~' {
                let distance = (1..=5)
                    .find(|d| {
                        [(x + d, y), (x - d, y), (x, y + d), (x, y - d)]
                            .iter()
                            .any(|&(a, b)| tile((a / 16, b / 16)) != '~')
                    })
                    .unwrap_or(6);
                color = match distance {
                    1 => 0x39775c,
                    2 => 0xf2d288,
                    3 => 0xa2eee1,
                    4 | 5 => 0x4bced0,
                    _ => {
                        if noise(x / 6, y) % 17 == 0 {
                            0x78e0df
                        } else {
                            0x36afc9
                        }
                    }
                };
            }
            c.dot(x, y, color);
        }
    }
    for y in 1..c.h - 2 {
        for x in 1..c.w - 2 {
            let n = noise(x, y);
            if n % 57 != 0 || path(x / 16, y / 16) || tile((x / 16, y / 16)) == '~' {
                continue;
            }
            c.rect(x, y, 1, 2, 0x499858);
            c.dot(x - 1, y, 0x60ab52);
            c.dot(x + 1, y - 1, 0x57a75c);
            if n % 5 == 0 {
                c.rect(
                    x - 1,
                    y - 1,
                    3,
                    1,
                    [0xffefba, 0xff8071, 0xffdb44][(n % 3) as usize],
                );
                c.dot(x, y - 2, 0xfff6ca);
            }
        }
    }
    // Lily pads and flowering reeds in the deeper water.
    for (cx, cy) in [(21, 10), (10, 17), (30, 17)] {
        for (dx, dy) in [(-17, -9), (-10, -5), (24, 13), (18, 16), (2, -15)] {
            let (x, y) = (cx * 16 + 8 + dx, cy * 16 + 8 + dy);
            c.oval(x, y + 1, 4, 2, 0x187989);
            c.oval(x, y, 4, 2, 0x50b96d);
            c.rect(x - 2, y - 1, 4, 1, 0xa3db66);
            if dx == 24 || dx == -17 {
                c.oval(x, y - 2, 2, 1, 0xff9ba5);
                c.dot(x, y - 3, LIGHT);
            }
        }
    }
    c.image()
}
pub fn tree() -> Texture {
    let mut c = Canvas::new(32, 40);
    c.oval(16, 32, 13, 4, 0x549454);
    c.rect(12, 19, 8, 15, INK);
    c.rect(13, 20, 6, 13, 0x794045);
    c.rect(14, 24, 2, 9, 0xc07a45);
    c.rect(10, 33, 12, 2, 0x583443);
    for (x, y, r) in [
        (16, 20, 10),
        (9, 19, 8),
        (23, 18, 8),
        (15, 13, 10),
        (10, 11, 7),
        (21, 10, 7),
        (15, 7, 7),
    ] {
        for (dx, dy, dr, col) in [
            (0, 0, 0, 0x204849),
            (0, -1, 1, 0x21694c),
            (-1, -2, 2, 0x2a9255),
            (-2, -3, 3, 0x54b34e),
            (-2, -4, 5, 0x9dd94d),
        ] {
            c.oval(x + dx, y + dy, r - dr, r - dr, col);
        }
        c.rect(x - 4, y - 4, 3, 1, 0xc7e958);
        c.rect(x + 1, y - 2, 2, 2, 0x86cf47);
    }
    for (x, y) in [(7, 17), (21, 10), (18, 22)] {
        c.oval(x, y, 2, 2, 0x853e41);
        c.oval(x, y - 1, 2, 1, 0xff6646);
        c.dot(x - 1, y - 1, LIGHT);
    }
    c.image()
}
pub fn rock() -> Texture {
    let mut c = Canvas::new(18, 16);
    c.oval(9, 12, 8, 3, 0x549454);
    c.oval(9, 8, 8, 6, INK);
    c.oval(9, 8, 7, 5, 0x586681);
    c.oval(8, 6, 6, 4, 0x8da1aa);
    c.oval(7, 5, 4, 2, 0xc9d2bf);
    c.rect(3, 10, 3, 2, 0x788b99);
    c.image()
}
pub fn fence() -> Texture {
    let mut c = Canvas::new(16, 16);
    for y in [5, 10] {
        c.rect(0, y, 16, 4, 0x804237);
        c.rect(0, y, 16, 2, 0xd28044);
        c.rect(0, y, 16, 1, 0xffca72);
    }
    c.rect(5, 1, 6, 15, 0x623338);
    c.rect(6, 2, 4, 12, 0xcd7440);
    c.rect(6, 2, 4, 2, 0xffce80);
    c.dot(7, 6, INK);
    c.image()
}
pub fn gem() -> Texture {
    let mut c = Canvas::new(14, 16);
    for y in -7i32..=7 {
        for x in -6i32..=6 {
            let d = x.abs() * 6 + y.abs() * 5;
            let col = match d {
                0..=12 => LIGHT,
                13..=21 => GOLD,
                22..=27 => 0xff893d,
                28..=31 => 0x872d53,
                32..=36 => LIGHT,
                _ => continue,
            };
            c.dot(7 + x, 8 + y, col);
        }
    }
    c.rect(1, 2, 3, 1, LIGHT);
    c.rect(2, 1, 1, 3, LIGHT);
    c.image()
}
pub fn gate(open: bool) -> Texture {
    let mut c = Canvas::new(30, 30);
    let color = if open { 0x6af7ef } else { 0xe25b50 };
    c.oval(15, 24, 14, 4, 0x528949);
    c.oval(15, 23, 10, 3, 0xf7d987);
    if open {
        c.oval(15, 15, 8, 10, 0x28bcbd);
        c.oval(15, 16, 5, 8, 0xa1fff1);
    }
    for x in [3, 22] {
        c.rect(x, 4, 6, 22, INK);
        c.rect(x + 1, 4, 4, 20, 0xb86740);
        c.rect(x + 1, 5, 1, 18, 0xffbc64);
    }
    for n in 0..6 {
        c.rect(2 + n, 8 - n, 26 - 2 * n, 3, INK);
        c.rect(2 + n, 8 - n, 26 - 2 * n, 2, color);
    }
    c.oval(15, 6, 4, 4, INK);
    c.oval(15, 6, 3, 3, GOLD);
    if !open {
        c.rect(8, 17, 15, 4, INK);
        c.rect(8, 18, 15, 2, color);
    }
    c.image()
}
