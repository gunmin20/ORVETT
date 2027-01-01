use super::*;
pub const WIDTH: i32 = 40;
pub const HEIGHT: i32 = 28;
pub const TILE: f32 = 48.;
pub type Cell = (i32, i32);
pub const START: Cell = (16, 13);
pub const EXIT: Cell = (34, 6);
pub const GEMS: [Cell; 12] = [
    (19, 13),
    (24, 16),
    (27, 21),
    (34, 22),
    (35, 14),
    (26, 6),
    (16, 5),
    (9, 8),
    (6, 13),
    (5, 22),
    (13, 19),
    (17, 16),
];
pub struct Gem(pub usize);
pub fn point((x, y): Cell) -> Vec2 {
    Vec2::new(x as f32 + 0.5, -y as f32 - 0.5) * TILE
}
pub fn path(x: i32, y: i32) -> bool {
    ([6, 13, 21].contains(&y) && (4..=36).contains(&x))
        || ([6, 16, 26, 34].contains(&x) && (4..=23).contains(&y))
}
pub fn tile(cell: Cell) -> char {
    let (x, y) = cell;
    if x <= 0 || x >= WIDTH - 1 || y <= 0 || y >= HEIGHT - 1 {
        return 'T';
    }
    if path(x, y) || GEMS.contains(&cell) {
        return ' ';
    }
    for (cx, cy) in [(21, 10), (10, 17), (30, 17)] {
        if (x - cx) * (x - cx) + 2 * (y - cy) * (y - cy) <= 8 {
            return '~';
        }
    }
    if (y == 11 && (10..=14).contains(&x))
        || (y == 16 && (18..=21).contains(&x))
        || (y == 8 && (28..=32).contains(&x))
        || (y == 19 && (20..=24).contains(&x))
    {
        return 'F';
    }
    if [
        (12, 10),
        (14, 16),
        (23, 15),
        (9, 14),
        (18, 9),
        (30, 10),
        (32, 20),
        (4, 10),
    ]
    .contains(&cell)
    {
        return 'T';
    }
    let n = (x * 137 + y * 71 + x * y * 13) % 101;
    if n < 10 {
        'T'
    } else if n < 15 {
        'R'
    } else {
        ' '
    }
}
pub fn spawn(w: &mut World, image: &Texture, pos: Vec2, order: i32, scale: f32) -> Entity {
    let e = w.spawn();
    let mut s = Sprite::new(image.clone());
    s.size *= scale;
    s.order = order;
    w.insert(e, s).unwrap();
    w.insert(
        e,
        Transform2D {
            translation: pos,
            ..Default::default()
        },
    )
    .unwrap();
    e
}
fn body(w: &mut World, e: Entity, p: Vec2, shape: Shape, trigger: bool) {
    let mut c = Collider::new(p, shape).unwrap();
    c.fixed = true;
    c.trigger = trigger;
    w.insert(e, c).unwrap();
}
pub struct Level {
    pub player: Entity,
    pub exit: Entity,
    shadow: Entity,
    gems: Vec<Entity>,
    gate: [Texture; 2],
    sheet: SpriteSheet,
    motion: hero::Motion,
}
impl Level {
    pub fn build(w: &mut World) -> Self {
        spawn(
            w,
            &art::ground(),
            Vec2::new(WIDTH as f32, -HEIGHT as f32) * 24.,
            -100,
            3.,
        );
        let tree = art::tree();
        let stone = art::rock();
        let fence = art::fence();
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let p = point((x, y));
                let layer = y * 48 + 24;
                let (image, dy, half) = match tile((x, y)) {
                    'T' => (&tree, 30., 17.),
                    'R' => (&stone, 6., 17.),
                    'F' => (&fence, 6., 23.),
                    '~' => {
                        let e = w.spawn();
                        body(
                            w,
                            e,
                            p,
                            Shape::Aabb {
                                half: Vec2::splat(24.),
                            },
                            false,
                        );
                        continue;
                    }
                    _ => continue,
                };
                let e = spawn(w, image, p + Vec2::Y * dy, layer, 3.);
                body(
                    w,
                    e,
                    p,
                    Shape::Aabb {
                        half: if x == 0 || y == 0 || x == WIDTH - 1 || y == HEIGHT - 1 {
                            Vec2::splat(24.)
                        } else {
                            Vec2::splat(half)
                        },
                    },
                    false,
                );
            }
        }
        let gate = [art::gate(false), art::gate(true)];
        let exit = spawn(w, &gate[0], point(EXIT) + Vec2::Y * 21., 1, 3.);
        body(w, exit, point(EXIT), Shape::Circle { radius: 16. }, true);
        let gem = art::gem();
        let gems = GEMS
            .iter()
            .enumerate()
            .map(|(n, &cell)| {
                let p = point(cell);
                let e = spawn(w, &gem, p, 1800, 3.);
                body(w, e, p, Shape::Circle { radius: 13. }, true);
                w.insert(e, Gem(n)).unwrap();
                e
            })
            .collect();
        let sheet = hero::sheet();
        let motion = hero::Motion::new(&sheet);
        let shadow = spawn(w, &art::shadow(), point(START), 0, 3.);
        let player = spawn(w, &sheet.frame(0).unwrap(), point(START), 1, 3.);
        w.get_mut::<Sprite>(player).unwrap().anchor = Vec2::new(0.5, 22. / 24.);
        w.insert(
            player,
            Collider::new(point(START), Shape::Circle { radius: 11. }).unwrap(),
        )
        .unwrap();
        let mut level = Self {
            player,
            shadow,
            exit,
            gems,
            gate,
            sheet,
            motion,
        };
        level.restart(w);
        level
    }
    pub fn restart(&mut self, w: &mut World) {
        self.motion = hero::Motion::new(&self.sheet);
        w.get_mut::<Collider>(self.player).unwrap().center = point(START);
        w.get_mut::<Sprite>(self.player).unwrap().flip_x = false;
        for &e in &self.gems {
            w.get_mut::<Sprite>(e).unwrap().visible = true;
        }
        self.animate(w, State::default(), Vec2::ZERO, false);
    }
    pub fn animate(&mut self, w: &mut World, state: State, travel: Vec2, sprint: bool) {
        let s = w.get_mut::<Sprite>(self.player).unwrap();
        s.order = (-state.position.y).round() as i32;
        self.motion.update(
            s,
            if travel == Vec2::ZERO {
                0
            } else if sprint {
                2
            } else {
                1
            },
            travel.x,
        );
        for e in [self.player, self.shadow] {
            w.get_mut::<Transform2D>(e).unwrap().translation = state.position.round();
        }
        for (n, &e) in self.gems.iter().enumerate() {
            let bob = ((state.ticks as f32 * 0.1 + n as f32).sin() * 4.).round();
            w.get_mut::<Transform2D>(e).unwrap().translation =
                point(GEMS[n]) + Vec2::Y * (bob + 10.);
        }
        w.get_mut::<Sprite>(self.exit).unwrap().texture =
            self.gate[usize::from(state.count() == GEMS.len())].clone();
    }
}
