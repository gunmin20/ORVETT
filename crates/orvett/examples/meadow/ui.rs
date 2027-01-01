use super::{art::Canvas, *};

// Five columns per glyph, one byte per row.
fn glyph(c: char) -> [u8; 7] {
    match c {
        'A' => [14, 17, 17, 31, 17, 17, 17],
        'B' => [30, 17, 17, 30, 17, 17, 30],
        'C' => [15, 16, 16, 16, 16, 16, 15],
        'D' => [30, 17, 17, 17, 17, 17, 30],
        'E' => [31, 16, 16, 30, 16, 16, 31],
        'F' => [31, 16, 16, 30, 16, 16, 16],
        'G' => [15, 16, 16, 23, 17, 17, 15],
        'H' => [17, 17, 17, 31, 17, 17, 17],
        'I' => [31, 4, 4, 4, 4, 4, 31],
        'J' => [7, 2, 2, 2, 2, 18, 12],
        'K' => [17, 18, 20, 24, 20, 18, 17],
        'L' => [16, 16, 16, 16, 16, 16, 31],
        'M' => [17, 27, 21, 21, 17, 17, 17],
        'N' => [17, 25, 25, 21, 19, 19, 17],
        'O' => [14, 17, 17, 17, 17, 17, 14],
        'P' => [30, 17, 17, 30, 16, 16, 16],
        'Q' => [14, 17, 17, 17, 21, 18, 13],
        'R' => [30, 17, 17, 30, 20, 18, 17],
        'S' => [15, 16, 16, 14, 1, 1, 30],
        'T' => [31, 4, 4, 4, 4, 4, 4],
        'U' => [17, 17, 17, 17, 17, 17, 14],
        'V' => [17, 17, 17, 17, 17, 10, 4],
        'W' => [17, 17, 17, 21, 21, 21, 10],
        'X' => [17, 17, 10, 4, 10, 17, 17],
        'Y' => [17, 17, 10, 4, 4, 4, 4],
        'Z' => [31, 1, 2, 4, 8, 16, 31],
        '0' => [14, 17, 19, 21, 25, 17, 14],
        '1' => [4, 12, 4, 4, 4, 4, 14],
        '2' => [14, 17, 1, 2, 4, 8, 31],
        '3' => [30, 1, 1, 14, 1, 1, 30],
        '4' => [2, 6, 10, 18, 31, 2, 2],
        '5' => [31, 16, 16, 30, 1, 1, 30],
        '6' => [14, 16, 16, 30, 17, 17, 14],
        '7' => [31, 1, 2, 4, 8, 8, 8],
        '8' => [14, 17, 17, 14, 17, 17, 14],
        '9' => [14, 17, 17, 15, 1, 1, 14],
        '/' => [1, 1, 2, 4, 8, 16, 16],
        _ => [0; 7],
    }
}
fn panel(lines: &[&str]) -> Texture {
    let width = lines.iter().map(|s| s.len()).max().unwrap() as i32 * 6 + 14;
    let height = lines.len() as i32 * 12 + 8;
    let mut c = Canvas::new(width, height);
    for (i, color) in [0x162a3a, 0xffda83, 0x183449, 0x203d50]
        .into_iter()
        .enumerate()
    {
        let i = i as i32;
        c.rect(i + 2, i, width - 2 * i - 4, height - 2 * i, color);
        c.rect(i, i + 2, width - 2 * i, height - 2 * i - 4, color);
    }
    for (line, s) in lines.iter().enumerate() {
        let x0 = (width - s.len() as i32 * 6) / 2;
        for (n, ch) in s.chars().enumerate() {
            for (y, row) in glyph(ch).iter().enumerate() {
                for x in 0..5 {
                    if row & (16 >> x) != 0 {
                        c.dot(
                            x0 + n as i32 * 6 + x,
                            6 + line as i32 * 12 + y as i32,
                            if line == 0 { 0xffdf83 } else { 0xfff6d8 },
                        );
                    }
                }
            }
        }
    }
    c.image()
}
pub struct Hud {
    labels: [Entity; 4],
    progress: Vec<Texture>,
    states: [Texture; 2],
}
impl Hud {
    pub fn new(w: &mut World) -> Self {
        let progress: Vec<_> = (0..=GEMS.len())
            .map(|i| {
                if i == GEMS.len() {
                    panel(&["GEMS 12/12", "GATE NE"])
                } else {
                    panel(&[&format!("GEMS {i:02}/12")])
                }
            })
            .collect();
        let states = [
            panel(&["PAUSED", "P RESUME   R RESTART"]),
            panel(&["MEADOW COMPLETE", "12 GEMS FOUND", "R TO PLAY AGAIN"]),
        ];
        let labels = [
            panel(&["ORVETT MEADOW"]),
            progress[0].clone(),
            panel(&["WASD MOVE   SHIFT RUN   P PAUSE   R RESET   ESC QUIT"]),
            states[0].clone(),
        ]
        .map(|t| spawn(w, &t, Vec2::ZERO, 3000, 1.));
        Self {
            labels,
            progress,
            states,
        }
    }
    pub fn place(&self, w: &mut World, state: State, aspect: f32) {
        let cam = *w.resource::<Camera2D>().unwrap();
        let width = 540. * aspect;
        let fit = (width / 760.).min(1.);
        for (i, &e) in self.labels.iter().enumerate() {
            let s = w.get_mut::<Sprite>(e).unwrap();
            match i {
                1 => s.texture = self.progress[state.count()].clone(),
                3 => {
                    s.visible = state.won || state.paused;
                    s.texture = self.states[usize::from(state.won)].clone();
                }
                _ => {}
            }
            let [a, b] = s.texture.size();
            let size = Vec2::new(a as f32, b as f32) * [3., 3., 2., 4.][i] * fit;
            s.size = size / cam.zoom();
            let corners = (Vec2::new(width, 540.) - size) * 0.5 - Vec2::splat(12.);
            let offset = match i {
                0 => Vec2::new(-corners.x, corners.y),
                1 => corners,
                2 => Vec2::new(0., -corners.y),
                _ => Vec2::ZERO,
            };
            w.get_mut::<Transform2D>(e).unwrap().translation = cam.position + offset / cam.zoom();
        }
    }
}
