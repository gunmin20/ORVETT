//! Finite, row-major tile layers. Rows advance towards negative world Y.
use glam::Vec2;
use orvett_collision::{Collider, Shape};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type TileId = char;
pub type TileSet = BTreeMap<TileId, TileProperties>;
pub type TileCoordinates = (i32, i32);
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct TileCollider {
    pub half: [f32; 2],
    #[serde(default)]
    pub trigger: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TileProperties {
    pub name: String,
    pub collider: Option<TileCollider>,
    #[serde(default)]
    pub metadata: BTreeMap<String, String>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tile {
    pub id: TileId,
    pub at: TileCoordinates,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TileBounds {
    pub min: TileCoordinates,
    pub end: TileCoordinates,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TilemapConfig {
    pub width: u32,
    pub height: u32,
    pub size: f32,
    #[serde(default)]
    pub origin: TileCoordinates,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TileLayer {
    pub name: String,
    pub visible: bool,
    pub order: i32,
    rows: Vec<String>,
    #[serde(skip)]
    dirty: Option<TileBounds>,
}
impl TileLayer {
    pub fn new(name: String, order: i32) -> Self {
        Self {
            name,
            visible: true,
            order,
            rows: vec![],
            dirty: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Document {
    version: u32,
    config: TilemapConfig,
    tiles: TileSet,
    layers: Vec<TileLayer>,
    #[serde(default)]
    objects: BTreeMap<String, TileCoordinates>,
    #[serde(default)]
    metadata: BTreeMap<String, String>,
}
#[derive(Debug, Clone)]
pub struct TileMap(Document);
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MapError(pub &'static str);
impl std::fmt::Display for MapError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}
impl std::error::Error for MapError {}
type Result<T> = std::result::Result<T, MapError>;
impl TilemapConfig {
    fn validate(&self, layers: usize) -> Result<()> {
        let (x, y) = self.origin;
        if !(1..=32).contains(&layers)
            || self.width == 0
            || self.height == 0
            || self.width > 8192
            || self.height > 8192
            || u64::from(self.width) * u64::from(self.height) * layers as u64 > 4_194_304
            || !self.size.is_finite()
            || !(0.001..=1e6).contains(&self.size)
            || x.unsigned_abs() > 1_000_000
            || y.unsigned_abs() > 1_000_000
        {
            return Err(MapError("invalid map extent"));
        }
        Ok(())
    }
    fn contains(&self, (x, y): TileCoordinates) -> bool {
        (self.origin.0..self.origin.0 + self.width as i32).contains(&x)
            && (self.origin.1..self.origin.1 + self.height as i32).contains(&y)
    }
}
impl TileMap {
    pub fn new(config: TilemapConfig, tiles: TileSet, mut layers: Vec<TileLayer>) -> Result<Self> {
        config.validate(layers.len())?;
        for l in &mut layers {
            l.rows = vec![".".repeat(config.width as usize); config.height as usize];
        }
        Self::checked(Document {
            version: 1,
            config,
            tiles,
            layers,
            objects: BTreeMap::new(),
            metadata: BTreeMap::new(),
        })
    }
    pub fn from_json(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > 8 * 1024 * 1024 {
            return Err(MapError("map file too large"));
        }
        Self::checked(serde_json::from_slice(bytes).map_err(|_| MapError("invalid map JSON"))?)
    }
    pub fn to_json(&self) -> Result<String> {
        serde_json::to_string_pretty(&self.0).map_err(|_| MapError("map serialization failed"))
    }
    fn checked(mut d: Document) -> Result<Self> {
        let c = &d.config;
        c.validate(d.layers.len())?;
        if d.version != 1
            || d.tiles.is_empty()
            || d.tiles.iter().any(|(&id, p)| {
                !id.is_ascii_graphic()
                    || id == '.'
                    || p.collider.is_some_and(|b| {
                        b.half
                            .iter()
                            .any(|&h| !h.is_finite() || h <= 0. || h > c.size * 0.5)
                    })
            })
        {
            return Err(MapError("invalid version or tile set"));
        }
        let mut names = std::collections::BTreeSet::new();
        for l in &d.layers {
            if l.name.is_empty()
                || !names.insert(&l.name)
                || l.rows.len() != c.height as usize
                || l.rows.iter().any(|s| {
                    s.len() != c.width as usize
                        || !s.is_ascii()
                        || s.chars().any(|id| id != '.' && !d.tiles.contains_key(&id))
                })
            {
                return Err(MapError("invalid layer or tile"));
            }
        }
        if d.objects.values().any(|&p| !c.contains(p)) {
            return Err(MapError("object outside map"));
        }
        d.layers.sort_by_key(|l| l.order);
        let mut m = Self(d);
        m.invalidate();
        Ok(m)
    }
    pub fn config(&self) -> &TilemapConfig {
        &self.0.config
    }
    pub fn tiles(&self) -> &TileSet {
        &self.0.tiles
    }
    pub fn layers(&self) -> &[TileLayer] {
        &self.0.layers
    }
    pub fn objects(&self) -> &BTreeMap<String, TileCoordinates> {
        &self.0.objects
    }
    pub fn metadata(&self) -> &BTreeMap<String, String> {
        &self.0.metadata
    }
    pub fn bounds(&self) -> TileBounds {
        let c = self.config();
        let (x, y) = c.origin;
        TileBounds {
            min: (x, y),
            end: (x + c.width as i32, y + c.height as i32),
        }
    }
    fn invalidate(&mut self) {
        let b = self.bounds();
        for l in &mut self.0.layers {
            l.dirty = Some(b)
        }
    }
    pub fn resize(&mut self, width: u32, height: u32) -> Result<()> {
        let c = TilemapConfig {
            width,
            height,
            ..*self.config()
        };
        c.validate(self.layers().len())?;
        if self.objects().values().any(|&p| !c.contains(p)) {
            return Err(MapError("would remove object"));
        }
        for l in &mut self.0.layers {
            l.rows.resize_with(height as usize, String::new);
            for row in &mut l.rows {
                row.truncate(width as usize);
                row.extend(std::iter::repeat_n('.', width as usize - row.len()));
            }
        }
        self.0.config = c;
        self.invalidate();
        Ok(())
    }
    pub fn center(&self, (x, y): TileCoordinates) -> Vec2 {
        Vec2::new(x as f32 + 0.5, -y as f32 - 0.5) * self.config().size
    }
    pub fn coordinates(&self, p: Vec2) -> Option<TileCoordinates> {
        if !p.is_finite() {
            return None;
        }
        let q = p / self.config().size;
        let cell = (q.x.floor() as i32, (-q.y).floor() as i32);
        self.config().contains(cell).then_some(cell)
    }
    pub fn get(&self, index: usize, p: TileCoordinates) -> Option<Tile> {
        let c = self.config();
        if !c.contains(p) {
            return None;
        }
        let id = self.layers().get(index)?.rows[(p.1 - c.origin.1) as usize].as_bytes()
            [(p.0 - c.origin.0) as usize] as char;
        (id != '.').then_some(Tile { id, at: p })
    }
    pub fn collider(&self, index: usize, p: TileCoordinates) -> Option<Collider> {
        let b = self.tiles()[&self.get(index, p)?.id].collider?;
        let mut c = Collider::new(
            self.center(p),
            Shape::Aabb {
                half: b.half.into(),
            },
        )?;
        c.fixed = true;
        c.trigger = b.trigger;
        Some(c)
    }
    fn layer(&mut self, i: usize) -> Result<&mut TileLayer> {
        self.0.layers.get_mut(i).ok_or(MapError("invalid layer"))
    }
    pub fn set_visible(&mut self, i: usize, visible: bool) -> Result<()> {
        let bounds = self.bounds();
        let l = self.layer(i)?;
        if l.visible != visible {
            l.visible = visible;
            l.dirty = Some(bounds);
        }
        Ok(())
    }
    pub fn take_dirty(&mut self, i: usize) -> Result<Option<TileBounds>> {
        Ok(self.layer(i)?.dirty.take())
    }
    pub fn set(&mut self, i: usize, p: TileCoordinates, id: Option<TileId>) -> Result<()> {
        if !self.config().contains(p) || id.is_some_and(|k| !self.tiles().contains_key(&k)) {
            return Err(MapError("invalid cell or tile"));
        }
        let (x, y) = self.config().origin;
        let a = (p.0 - x) as usize;
        let l = self.layer(i)?;
        let row = &mut l.rows[(p.1 - y) as usize];
        let key = id.unwrap_or('.');
        if row.as_bytes()[a] == key as u8 {
            return Ok(());
        }
        row.replace_range(a..a + 1, &key.to_string());
        let b = l.dirty.get_or_insert(TileBounds { min: p, end: p });
        b.min = (b.min.0.min(p.0), b.min.1.min(p.1));
        b.end = (b.end.0.max(p.0 + 1), b.end.1.max(p.1 + 1));
        Ok(())
    }
    pub fn view(&self, center: Vec2, half: Vec2) -> TileBounds {
        let b = self.bounds();
        if !center.is_finite() || !half.is_finite() || half.min_element() <= 0. {
            return TileBounds {
                min: b.min,
                end: b.min,
            };
        }
        let q = center * Vec2::new(1., -1.);
        let size = self.config().size;
        let clamp = |p: Vec2| {
            (
                (p.x as i32).clamp(b.min.0, b.end.0),
                (p.y as i32).clamp(b.min.1, b.end.1),
            )
        };
        TileBounds {
            min: clamp(((q - half) / size).floor()),
            end: clamp(((q + half) / size).ceil()),
        }
    }
    pub fn visible(&self, area: TileBounds) -> impl Iterator<Item = (usize, Tile)> + '_ {
        let b = self.bounds();
        self.layers()
            .iter()
            .enumerate()
            .filter(|(_, l)| l.visible)
            .flat_map(move |(i, _)| {
                (area.min.1.max(b.min.1)..area.end.1.min(b.end.1)).flat_map(move |y| {
                    (area.min.0.max(b.min.0)..area.end.0.min(b.end.0))
                        .filter_map(move |x| self.get(i, (x, y)).map(|t| (i, t)))
                })
            })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> TileMap {
        TileMap::new(
            TilemapConfig {
                width: 4,
                height: 3,
                size: 8.,
                origin: (-2, -1),
            },
            [(
                'x',
                TileProperties {
                    name: "wall".into(),
                    metadata: BTreeMap::new(),
                    collider: Some(TileCollider {
                        half: [4.; 2],
                        trigger: false,
                    }),
                },
            )]
            .into(),
            vec![
                TileLayer::new("front".into(), 2),
                TileLayer::new("back".into(), 1),
            ],
        )
        .unwrap()
    }
    #[test]
    fn edits_bounds_and_contacts() {
        let mut m = sample();
        assert_eq!(m.coordinates(Vec2::new(-0.1, 0.1)), Some((-1, -1)));
        assert_eq!(m.coordinates(Vec2::new(16., 0.)), None);
        assert_eq!(m.layers()[0].name, "back");
        m.take_dirty(0).unwrap();
        for x in [-1, 0] {
            m.set(0, (x, 0), Some('x')).unwrap();
        }
        assert_eq!(
            m.take_dirty(0).unwrap(),
            Some(TileBounds {
                min: (-1, 0),
                end: (1, 1)
            })
        );
        assert_eq!(
            m.visible(m.view(Vec2::new(-4., -4.), Vec2::splat(4.)))
                .count(),
            1
        );
        assert_eq!(
            m.collider(0, (0, 0))
                .unwrap()
                .contact(m.collider(0, (-1, 0)).unwrap())
                .unwrap()
                .1,
            0.
        );
        m.set_visible(0, false).unwrap();
        assert_eq!(m.visible(m.bounds()).count(), 0);
        m.resize(5, 6).unwrap();
        assert!(m.get(0, (0, 0)).is_some());
        m.set(0, (0, 0), None).unwrap();
        assert!(m.get(0, (0, 0)).is_none());
    }
    #[test]
    fn reject_corruption_and_excessive_allocations() {
        let mut m = sample();
        let raw = m.to_json().unwrap();
        for bad in [
            raw.replace("....", "?.xx"),
            raw.replace("front", "back"),
            raw.replace("\"version\": 1", "\"version\": 2"),
            "{}".into(),
            "{".into(),
        ] {
            assert!(TileMap::from_json(bad.as_bytes()).is_err());
        }
        for dims in [(0, 1), (u32::MAX, 2), (8192, 8192)] {
            assert!(m.resize(dims.0, dims.1).is_err())
        }
        assert!(m.set(0, (0, 0), Some('?')).is_err());
        assert!(m.set(0, (i32::MAX, 0), None).is_err());
        assert!(m.set(10, (0, 0), None).is_err());
        assert_eq!(
            TileMap::from_json(raw.as_bytes())
                .unwrap()
                .to_json()
                .unwrap(),
            raw
        );
    }
}
