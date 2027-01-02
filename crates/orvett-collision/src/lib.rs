//! Fixed-step collision queries without a renderer. Coordinates are world units.
pub use glam::Vec2;
use orvett_ecs::{Entity, World};

#[derive(Debug, Clone, Copy)]
pub enum Shape {
    Aabb { half: Vec2 },
    Circle { radius: f32 },
}
impl Shape {
    // A rounded rectangle represents the Minkowski sum of either pair.
    fn parts(self) -> (Vec2, f32) {
        match self {
            Self::Aabb { half } => (half, 0.),
            Self::Circle { radius } => (Vec2::ZERO, radius),
        }
    }
    fn extent(self) -> Vec2 {
        let (h, r) = self.parts();
        h + Vec2::splat(r)
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Collider {
    pub center: Vec2,
    shape: Shape,
    pub fixed: bool,
    pub trigger: bool,
    pub layer: u32,
    pub mask: u32,
}
impl Collider {
    pub fn new(center: Vec2, shape: Shape) -> Option<Self> {
        let half = shape.extent();
        if !center.is_finite() || !half.is_finite() || half.min_element() <= 0. {
            return None;
        }
        Some(Self {
            center,
            shape,
            fixed: false,
            trigger: false,
            layer: 1,
            mask: u32::MAX,
        })
    }
    pub fn shape(&self) -> Shape {
        self.shape
    }
    fn interacts(self, b: Self) -> bool {
        self.mask & b.layer != 0 && b.mask & self.layer != 0
    }
    fn sum(self, b: Self) -> (Vec2, f32) {
        let (h, r) = self.shape.parts();
        let (k, s) = b.shape.parts();
        (h + k, r + s)
    }
    /// Outward normal and penetration depth. Touching counts as contact.
    pub fn contact(self, b: Self) -> Option<(Vec2, f32)> {
        let (half, r) = self.sum(b);
        let p = self.center - b.center;
        let d = p - p.clamp(-half, half);
        let len = d.length();
        if len > r {
            return None;
        }
        if len > 0. {
            return Some((d / len, r - len));
        }
        let gap = half - p.abs();
        let i = usize::from(gap.y < gap.x);
        let mut n = Vec2::ZERO;
        n[i] = if p[i] < 0. { -1. } else { 1. };
        Some((n, gap[i] + r))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Enter,
    Stay,
    Exit,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContactEvent {
    pub pair: (Entity, Entity),
    pub phase: Phase,
}
#[derive(Default)]
pub struct Contacts {
    sorted: Vec<(Entity, Collider)>,
    previous: Vec<(Entity, Entity)>,
    current: Vec<(Entity, Entity)>,
    candidates: usize,
    events: Vec<ContactEvent>,
}
impl Contacts {
    pub fn candidates(&self) -> usize {
        self.candidates
    }
    /// Sweep by minimum X, skip fixed pairs and prune disjoint Y intervals.
    pub fn update(&mut self, world: &World) -> &[ContactEvent] {
        self.sorted.clear();
        self.events.clear();
        self.candidates = 0;
        self.current.clear();
        if world.query::<Collider>().all(|(_, c)| c.fixed) {
            self.events
                .extend(self.previous.drain(..).map(|pair| ContactEvent {
                    pair,
                    phase: Phase::Exit,
                }));
            return &self.events;
        }
        self.sorted
            .extend(world.query::<Collider>().map(|(e, c)| (e, *c)));
        let left = |c: Collider| c.center.x - c.shape.extent().x;
        self.sorted
            .sort_unstable_by(|a, b| left(a.1).total_cmp(&left(b.1)).then(a.0.cmp(&b.0)));

        for (i, &(e, a)) in self.sorted.iter().enumerate() {
            let half = a.shape.extent();
            for &(f, b) in &self.sorted[i + 1..] {
                if left(b) > a.center.x + half.x {
                    break;
                }
                if a.fixed && b.fixed
                    || !a.interacts(b)
                    || (a.center.y - b.center.y).abs() > half.y + b.shape.extent().y
                {
                    continue;
                }
                self.candidates += 1;
                if a.contact(b).is_some() {
                    self.current.push((e.min(f), e.max(f)));
                }
            }
        }
        // The sweep emits every pair exactly once. Retain buffers and merge in ID order.
        self.current.sort_unstable();
        let mut old = self.previous.iter().peekable();
        for &pair in &self.current {
            while old.peek().is_some_and(|&&p| p < pair) {
                old.next();
            }
            let phase = if old.peek() == Some(&&pair) {
                Phase::Stay
            } else {
                Phase::Enter
            };
            self.events.push(ContactEvent { pair, phase });
        }
        let mut live = self.current.iter().peekable();
        for &pair in &self.previous {
            while live.peek().is_some_and(|&&p| p < pair) {
                live.next();
            }
            if live.peek() != Some(&&pair) {
                self.events.push(ContactEvent {
                    pair,
                    phase: Phase::Exit,
                });
            }
        }
        std::mem::swap(&mut self.current, &mut self.previous);
        &self.events
    }
}

mod motion;
pub use motion::{Movement, move_kinematic};
