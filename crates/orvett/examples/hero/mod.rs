use orvett::prelude::*;

// Nine 20x24 frames. Red cap, cream scarf, teal coat and alternating boots.
pub fn sheet() -> SpriteSheet {
    let rows = [
        "       ##   ##",
        "      #yy###g#",
        "       #yggg#",
        "     ####gg####",
        "    #rrrrrrrrrr#",
        "   #rooorrrrrrdd#",
        "  #roorrrrrrrrrd#",
        "  #rrrrrrrrrrrrrr#",
        " #dddrrrrrrrrrrrrr#",
        "  ######dd########",
        "    #dbbwwwwwwww#",
        "    #dbww#wwww#w#",
        "    #dbww#wwww#w#",
        "     #dwwopwwwpo#",
        "    #yy#########",
        "  ##yy#yyyyyyy#",
        " #oyy#tttggggt#",
        "  ###w#ttgtygtw#",
        "    ###gggggg##",
        "      ########",
    ];
    let mut pixels = vec![0; 180 * 24 * 4];
    for frame in 0..9usize {
        let stride = [0, 0, 0, 1, 0, -1, 2, 0, -2][frame];
        let lift = [0, 1, 0, 1, 0, 1, 2, 0, 2][frame];
        let mut put = |x: usize, y: usize, c: char| {
            let rgb: u32 = match c {
                '#' => 0x22243d,
                'r' => 0xed5142,
                'd' => 0x923044,
                'o' => 0xff9555,
                'y' => 0xffda67,
                't' => 0x44cbc1,
                'g' => 0x147482,
                'w' => 0xffefce,
                'b' => 0x603444,
                'p' => 0xff987a,
                _ => return,
            };
            let i = (y * 180 + 20 * frame + x) * 4;
            pixels[i..i + 4].copy_from_slice(&[
                (rgb >> 16) as u8,
                (rgb >> 8) as u8,
                rgb as u8,
                255,
            ]);
        };
        for (y, row) in rows.iter().enumerate() {
            for (x, c) in row.chars().enumerate() {
                let x = x + usize::from(frame >= 6 && y < 14);
                put(
                    x,
                    y + 2 - lift,
                    if frame == 2 && y == 11 && c == '#' && (x == 9 || x == 14) {
                        'w'
                    } else {
                        c
                    },
                );
            }
        }
        for side in [-1, 1] {
            let left = (8 + side * 2 + side * stride) as usize;
            for y in 21 - lift..24 - usize::from(side * stride < 0) {
                for x in 0..4 {
                    put(left + x, y, if y == 22 && x == 1 { 'o' } else { '#' });
                }
            }
        }
    }
    SpriteSheet::grid(
        Texture::rgba(180, 24, pixels).unwrap(),
        [20, 24],
        [0; 2],
        [0; 2],
    )
    .unwrap()
}
pub struct Motion {
    clips: [AnimationClip; 3],
    state: usize,
    player: AnimationPlayer,
}
impl Motion {
    pub fn new(sheet: &SpriteSheet) -> Self {
        let clips = std::array::from_fn(|s| {
            AnimationClip::new(
                [0, 1, 2, 1]
                    .into_iter()
                    .enumerate()
                    .map(|(i, j)| AnimationFrame {
                        texture: sheet.frame(s as u32 * 3 + j).unwrap(),
                        ticks: [[28, 22, 5, 16], [10; 4], [5; 4]][s][i],
                    })
                    .collect(),
            )
            .unwrap()
        });
        Self {
            player: AnimationPlayer::new(clips[0].clone(), Playback::Loop),
            clips,
            state: 0,
        }
    }
    pub fn update(&mut self, s: &mut Sprite, state: usize, dx: f32) {
        if self.state != state {
            self.state = state;
            self.player = AnimationPlayer::new(self.clips[state].clone(), Playback::Loop);
        }
        if dx != 0. {
            s.flip_x = dx < 0.;
        }
        s.texture = self.player.frame().texture.clone();
        self.player.tick();
    }
}
