//! Original pixel art. Coordinates in this module are texels, Y down.
use orvett::prelude::*;

fn rgba(rgb: u32) -> [u8; 4] {
    [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8, 255]
}
fn bitmap(rows: &[&str]) -> Texture {
    let width = rows.iter().map(|r| r.len()).max().unwrap();
    let mut pixels = vec![0; width * rows.len() * 4];
    for (y, row) in rows.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            let color = match ch {
                '.' => continue,
                '#' => 0x162743,
                'b' => 0x324766,
                'm' => 0x527791,
                'r' => 0xdf4643,
                'o' => 0xff8045,
                'y' => 0xffcf62,
                'w' => 0xfff4cb,
                'c' => 0x5ceaea,
                't' => 0x28a0a7,
                'g' => 0x168271,
                'l' => 0x8ad658,
                'p' => 0xab68ea,
                'd' => 0x784254,
                'a' => 0xbb6942,
                _ => panic!("unknown pixel"),
            };
            let i = (y * width + x) * 4;
            pixels[i..i + 4].copy_from_slice(&rgba(color));
        }
    }
    Texture::rgba(width as u32, rows.len() as u32, pixels).unwrap()
}

pub fn courier() -> Texture {
    bitmap(&[
        "...........###.......",
        "..........#ywy#......",
        "...........#o#.......",
        "...........#b#.......",
        ".......#########.....",
        "......#wwwyyyyyo#....",
        ".....#wwyyyyyyyyo#...",
        ".....#wyy##########..",
        "....#tby#bbbbbbbbb#..",
        "....#cbt#b##c###c##..",
        "....#ttb#b##w###w##..",
        ".....#by#b##c###c##..",
        ".....#oyo#########...",
        "......#oooooyyyyo#...",
        ".####..##########....",
        "#rooor##rrrrrooo#....",
        ".##rrroooooorrrr#....",
        "...###b#########.....",
        "....#bt#wwyy#yob#....",
        "....#tc#byyo#yob#....",
        "....#bt#bbbb#bb#.....",
        ".....###t##t###......",
        ".......#b##b#........",
        "......#bm##bm#.......",
        "......####.###.......",
    ])
}
pub fn sign() -> Texture {
    bitmap(&[
        ".......##.......",
        "......#yo#......",
        ".######aa####...",
        "#yyyyyyyyyyyo#..",
        "#owwwwwww##yo#..",
        "#oyyyyyyyy##yo#.",
        "#oyyyy######byo#",
        "#oyyyyyyyy##yo#.",
        "#oaooaooo##oo#..",
        "#aaaaaaaaaaad#..",
        ".######ad####...",
        "......#ad#......",
        "......#ad#......",
        "......#ad#......",
        ".....##ad##.....",
        "....#ddbbbd#....",
    ])
}
pub fn flower() -> Texture {
    bitmap(&["..ww..", "wwyyww", "wwyyww", "..ww..", "lg.gl.", "..gg.."])
}
pub fn gem() -> Texture {
    bitmap(&[
        "....#....",
        "...#w#...",
        "..#wcy#..",
        ".#wccct#.",
        "#wccccct#",
        ".#ccctt#.",
        "..#ctt#..",
        "...#t#...",
        "....#....",
    ])
}
pub fn mushroom() -> Texture {
    bitmap(&[
        "...####...",
        "..#wror#..",
        ".#orrrww#.",
        "#rwrrrwwr#",
        "#wwrrwrrr#",
        ".#ddyydd#.",
        "...#ww#...",
        "..g#wy#l..",
        ".gg####gg.",
    ])
}

fn hash(x: i32, y: i32) -> u32 {
    let n = (x as u32)
        .wrapping_mul(374761393)
        .wrapping_add((y as u32).wrapping_mul(668265263));
    let v = (n ^ (n >> 13)).wrapping_mul(1274126177);
    v ^ (v >> 16)
}
pub fn pine() -> Texture {
    let mut pixels = Vec::new();
    for y in 0i32..40 {
        for x in -15i32..=15 {
            let mut rgb = None;
            let dx = x.abs();
            if (x * x + 9 * (y - 36).pow(2)) < 120 {
                rgb = Some(0x307a59);
            }
            if y >= 24 && dx <= 3 && y <= 36 {
                rgb = Some(if dx == 3 {
                    0x223f46
                } else if x < 0 {
                    0xa46142
                } else {
                    0x634045
                });
            }
            for (top, half) in [(13, 13), (6, 10), (0, 7)] {
                let h = y - top;
                let r = (h * 3 / 4).min(half);
                let edge = half + 5 + (half - dx) / 3 - (dx % 4) / 2;
                if h >= 0 && dx <= r && h <= edge {
                    let light = x + h / 3 + (hash(x / 2, y / 2) % 4) as i32;
                    rgb = Some(if h >= edge - 1 || dx == r {
                        0x174357
                    } else if h > edge - 4 || light > 11 {
                        0x10625a
                    } else if light > 6 {
                        0x138565
                    } else if light > 1 {
                        0x26aa65
                    } else if h > edge - 6 {
                        0x51bf55
                    } else {
                        0x8bd953
                    });
                }
            }
            pixels.extend(rgb.map(rgba).unwrap_or([0; 4]));
        }
    }
    Texture::rgba(31, 40, pixels).unwrap()
}

fn river(y: i32) -> i32 {
    -82 + (13. * (y as f32 * 0.042).sin()).round() as i32
}
fn terrain(x: i32, y: i32) -> u32 {
    let distance = (x - river(y)).abs();
    let n = hash(x, y);
    if (-121..=-44).contains(&x) && y.abs() <= 13 {
        if y.abs() == 13 || x % 7 == 0 {
            return 0x673c3b;
        }
        if y.abs() == 12 {
            return 0xffce78;
        }
        if y.abs() >= 10 || x % 7 == -1 {
            return 0xa65739;
        }
        if y.abs() == 8 && x % 7 == -4 {
            return 0x804433;
        }
        return if n % 19 < 2 {
            0xffbd61
        } else if (x / 7) % 2 == 0 {
            0xe79248
        } else {
            0xf0a457
        };
    }
    if distance <= 24 {
        if distance >= 23 {
            return 0x9af4cd;
        }
        if distance >= 20 {
            return 0x49d3bf;
        }
        if hash(x.div_euclid(6), y) % 39 == 1 {
            return 0x8ceadc;
        }
        return if (x + y).div_euclid(11) % 2 == 0 {
            0x229aba
        } else {
            0x24abc3
        };
    }
    if distance <= 27 {
        return if distance >= 26 { 0x72bc59 } else { 0x186774 };
    }
    let path = if x > 12 {
        (x as f32 * 0.043).sin() * 7.
    } else {
        0.
    };
    let d = (y - path as i32).abs();
    if d <= 11 + (hash(x.div_euclid(6), 0) % 4) as i32 {
        if d > 11 {
            return 0xc2b35a;
        }
        if n % 28 == 1 {
            return 0xd59655;
        }
        return if hash(x.div_euclid(5), y.div_euclid(3)) % 7 == 1 {
            0xffdf89
        } else {
            0xf6cc73
        };
    }
    if n % 67 == 3 {
        return 0xb7e468;
    }
    if n % 67 == 5 {
        return 0x52af58;
    }
    if (x.div_euclid(16) + y.div_euclid(16)).rem_euclid(2) == 0 {
        0x7dce62
    } else {
        0x75c862
    }
}
pub fn ground() -> Texture {
    let mut pixels = Vec::with_capacity(1280 * 640 * 4);
    for y in -320..320 {
        for x in -640..640 {
            pixels.extend(rgba(terrain(x, y)));
        }
    }
    Texture::rgba(1280, 640, pixels).unwrap()
}

pub fn forest() -> impl Iterator<Item = (i32, i32)> {
    (-7..=7).flat_map(|row| {
        (-16..=16).filter_map(move |col| {
            let n = hash(col, row);
            let x = col * 35 + (n % 18) as i32 - 9;
            let y = row * 36 + ((n >> 5) % 14) as i32 - 7;
            (row != 0 && (x - river(y)).abs() > 39 && (y.abs() > 60 || x.abs() > 120) && n % 7 != 0)
                .then_some((x, y))
        })
    })
}
