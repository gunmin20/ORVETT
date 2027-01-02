use super::*;
pub const WIDTH: i32 = 40;
pub const HEIGHT: i32 = 28;
pub const TILE: f32 = 48.;
pub type Cell = (i32, i32);
pub const COUNT: usize = 12;
#[derive(Clone, Copy)]
pub struct Places {
    pub start: Cell,
    pub exit: Cell,
    pub gems: [Cell; COUNT],
}
impl Places {
    pub fn read(map: &TileMap) -> Result<Self, String> {
        let c = map.config();
        if (c.width, c.height, c.size, c.origin) != (WIDTH as u32, HEIGHT as u32, TILE, (0, 0)) {
            return Err("Meadow requires 40x28 cells of size 48 at origin (0,0)".into());
        }
        for (&id, properties) in map.tiles() {
            if properties.collider.is_some() && !matches!(id, '~' | 'T' | 'B' | 'R' | 'F') {
                return Err(format!("unsupported Meadow obstacle {id}"));
            }
        }
        let read = |name: &str| {
            let p = *map
                .objects()
                .get(name)
                .ok_or_else(|| format!("missing Meadow object {name}"))?;
            if map.collider(0, p).is_some() {
                return Err(format!("blocked Meadow object {name}"));
            }
            Ok(p)
        };
        let mut gems = [(0, 0); COUNT];
        for (i, gem) in gems.iter_mut().enumerate() {
            *gem = read(&format!("gem{i:02}"))?;
        }
        Ok(Self {
            start: read("start")?,
            exit: read("exit")?,
            gems,
        })
    }
}
pub struct Gem(pub usize);
pub fn point((x, y): Cell) -> Vec2 {
    Vec2::new(x as f32 + 0.5, -y as f32 - 0.5) * TILE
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
    places: Places,
    pub exit: Entity,
    shadow: Entity,
    gems: Vec<Entity>,
    gate: [Texture; 2],
    sheet: SpriteSheet,
    motion: hero::Motion,
}
impl Level {
    pub fn build(w: &mut World, map: &TileMap, places: Places) -> Self {
        spawn(
            w,
            &art::ground(map),
            Vec2::new(WIDTH as f32, -HEIGHT as f32) * 24.,
            -100,
            3.,
        );
        let tree = art::tree();
        let stone = art::rock();
        let fence = art::fence();
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let cell = (x, y);
                let Some(c) = map.collider(0, cell) else {
                    continue;
                };
                let e = match map.get(0, cell).unwrap().id {
                    '~' => w.spawn(),
                    k => {
                        let (image, dy) = match k {
                            'T' | 'B' => (&tree, 30.),
                            'R' => (&stone, 6.),
                            'F' => (&fence, 6.),
                            _ => unreachable!(),
                        };
                        spawn(w, image, c.center + Vec2::Y * dy, y * 48 + 24, 3.)
                    }
                };
                w.insert(e, c).unwrap();
            }
        }
        let gate = [art::gate(false), art::gate(true)];
        let exit = spawn(w, &gate[0], point(places.exit) + Vec2::Y * 21., 1, 3.);
        body(
            w,
            exit,
            point(places.exit),
            Shape::Circle { radius: 16. },
            true,
        );
        let gem = art::gem();
        let gems = places
            .gems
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
        let shadow = spawn(w, &art::shadow(), point(places.start), 0, 3.);
        let player = spawn(w, &sheet.frame(0).unwrap(), point(places.start), 1, 3.);
        w.get_mut::<Sprite>(player).unwrap().anchor = Vec2::new(0.5, 22. / 24.);
        w.insert(
            player,
            Collider::new(point(places.start), Shape::Circle { radius: 11. }).unwrap(),
        )
        .unwrap();
        let mut level = Self {
            places,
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
        w.get_mut::<Collider>(self.player).unwrap().center = point(self.places.start);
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
                point(self.places.gems[n]) + Vec2::Y * (bob + 10.);
        }
        w.get_mut::<Sprite>(self.exit).unwrap().texture =
            self.gate[usize::from(state.count() == COUNT)].clone();
    }
}
