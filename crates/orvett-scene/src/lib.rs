//! Versioned scene authoring. Runtime entity handles are local to an instance.
use orvett_assets::{AssetError, AssetHandle, AssetLoader, AssetServer};
use orvett_collision::{Collider, Shape};
use orvett_ecs::{Entity, World};
use orvett_render::{
    AnimationClip, AnimationFrame, AnimationPlayer, Camera2D, Playback, Sprite, Texture,
    Transform2D, Vec2,
};
use orvett_tilemap::TileMap;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub type SceneVersion = u32;
pub type SceneId = String;
#[derive(Clone, Debug, PartialEq, Eq, Ord, PartialOrd, Serialize, Deserialize)]
pub struct ObjectId(pub String);
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ObjectName(pub String);
pub struct Link(pub Entity);
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneMetadata {
    pub id: SceneId,
    pub version: SceneVersion,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    pub metadata: SceneMetadata,
    pub objects: Vec<Object>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Object {
    pub id: ObjectId,
    pub name: ObjectName,
    pub link: Option<ObjectId>,
    pub components: Vec<Component>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ComponentKind {
    Transform,
    Camera,
    Sprite,
    Collider,
    Animation,
    Tilemap,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum Component {
    Transform {
        position: [f32; 2],
        rotation: f32,
        scale: [f32; 2],
    },
    Camera {
        position: [f32; 2],
        zoom: f32,
    },
    Sprite {
        image: String,
        size: [f32; 2],
        #[serde(default = "white")]
        tint: [f32; 4],
        #[serde(default = "middle")]
        anchor: [f32; 2],
        #[serde(default)]
        flip: [bool; 2],
        #[serde(default)]
        order: i32,
        #[serde(default = "yes")]
        visible: bool,
    },
    Collider {
        center: [f32; 2],
        shape: Geometry,
        fixed: bool,
        trigger: bool,
        layer: u32,
        mask: u32,
    },
    Animation {
        frames: Vec<(String, u32)>,
        mode: Mode,
        #[serde(default = "normal")]
        speed: u16,
        #[serde(default)]
        reverse: bool,
    },
    Tilemap {
        path: String,
    },
}
fn white() -> [f32; 4] {
    [1.; 4]
}
fn middle() -> [f32; 2] {
    [0.5; 2]
}
fn yes() -> bool {
    true
}
fn normal() -> u16 {
    100
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum Geometry {
    Box([f32; 2]),
    Circle(f32),
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum Mode {
    Loop,
    Once,
    PingPong,
}
impl Component {
    fn kind(&self) -> ComponentKind {
        match self {
            Self::Transform { .. } => ComponentKind::Transform,
            Self::Camera { .. } => ComponentKind::Camera,
            Self::Sprite { .. } => ComponentKind::Sprite,
            Self::Collider { .. } => ComponentKind::Collider,
            Self::Animation { .. } => ComponentKind::Animation,
            Self::Tilemap { .. } => ComponentKind::Tilemap,
        }
    }
}
#[derive(Debug)]
pub enum SceneError {
    Invalid(&'static str),
    Json(serde_json::Error),
    Asset(AssetError),
    Io(std::io::Error),
}
impl std::fmt::Display for SceneError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "scene error {self:?}")
    }
}
impl std::error::Error for SceneError {}
impl From<AssetError> for SceneError {
    fn from(e: AssetError) -> Self {
        Self::Asset(e)
    }
}
type Result<T> = std::result::Result<T, SceneError>;
use SceneError::Invalid;
pub struct SceneSerializer;
impl SceneSerializer {
    pub fn encode(s: &Scene) -> Result<String> {
        s.validate()?;
        let json = serde_json::to_string_pretty(s).map_err(SceneError::Json)?;
        if json.len() > MAX {
            return Err(Invalid("scene too large"));
        }
        Ok(json)
    }
    pub fn save(s: &Scene, path: impl AsRef<std::path::Path>) -> Result<()> {
        std::fs::write(path, Self::encode(s)?).map_err(SceneError::Io)
    }
}
const MAX: usize = 4 * 1024 * 1024;
fn valid(v: [f32; 2]) -> bool {
    Vec2::from(v).is_finite()
}
impl Scene {
    pub fn new(id: SceneId) -> Self {
        Self {
            metadata: SceneMetadata { id, version: 1 },
            objects: Vec::new(),
        }
    }
    fn validate(&self) -> Result<()> {
        if self.metadata.version != 1
            || self.metadata.id.trim().is_empty()
            || self.objects.len() > 32768
        {
            return Err(Invalid("version, scene ID or object limit"));
        }
        let mut ids = BTreeSet::new();
        for o in &self.objects {
            if o.id.0.trim().is_empty() || !ids.insert(&o.id) {
                return Err(Invalid("missing or duplicate object ID"));
            }
            let mut kinds = BTreeSet::new();
            for c in &o.components {
                if !kinds.insert(c.kind()) {
                    return Err(Invalid("duplicate component"));
                }
                let ok = match c {
                    Component::Transform {
                        position,
                        rotation,
                        scale,
                    } => valid(*position) && rotation.is_finite() && valid(*scale),
                    Component::Camera { position, zoom } => {
                        valid(*position) && Camera2D::default().set_zoom(*zoom).is_ok()
                    }
                    Component::Sprite {
                        size, anchor, tint, ..
                    } => {
                        valid(*size)
                            && Vec2::from(*size).min_element() > 0.
                            && valid(*anchor)
                            && tint.iter().all(|c| c.is_finite())
                    }
                    Component::Collider { center, shape, .. } => {
                        Collider::new((*center).into(), shape.runtime()).is_some()
                    }
                    Component::Animation { frames, .. } => {
                        !frames.is_empty()
                            && frames.len() <= 4096
                            && frames.iter().all(|(_, t)| *t > 0)
                    }
                    Component::Tilemap { .. } => true,
                };
                if !ok {
                    return Err(Invalid("invalid component data"));
                }
            }
        }
        for o in &self.objects {
            if o.link.as_ref().is_some_and(|id| !ids.contains(id)) {
                return Err(Invalid("dangling link"));
            }
        }
        Ok(())
    }
}
impl Geometry {
    fn runtime(self) -> Shape {
        match self {
            Self::Box(half) => Shape::Aabb { half: half.into() },
            Self::Circle(radius) => Shape::Circle { radius },
        }
    }
}
impl AssetLoader for Scene {
    fn decode(b: Vec<u8>, _: &mut AssetServer) -> std::result::Result<Self, AssetError> {
        SceneLoader::parse(&b).map_err(|e| AssetError::Decode(e.to_string()))
    }
    fn bytes(&self) -> usize {
        self.objects.len() * std::mem::size_of::<Object>()
    }
}
#[derive(Default)]
pub struct SceneLoader {
    enabled: BTreeSet<ComponentKind>,
}
impl SceneLoader {
    pub fn register(&mut self, k: ComponentKind) {
        self.enabled.insert(k);
    }
    pub fn standard() -> Self {
        use ComponentKind::*;
        Self {
            enabled: [Transform, Camera, Sprite, Collider, Tilemap, Animation].into(),
        }
    }
    pub fn parse(bytes: &[u8]) -> Result<Scene> {
        if bytes.len() > MAX {
            return Err(Invalid("scene too large"));
        }
        let scene: Scene = serde_json::from_slice(bytes).map_err(SceneError::Json)?;
        scene.validate()?;
        Ok(scene)
    }
    fn build(&self, s: &Scene, assets: &mut AssetServer) -> Result<World> {
        s.validate()?;
        let mut w = World::default();
        let mut ids = BTreeMap::new();
        for o in &s.objects {
            let e = w.spawn();
            ids.insert(&o.id, e);
            w.insert(e, o.id.clone()).unwrap();
            w.insert(e, o.name.clone()).unwrap();
        }
        for o in &s.objects {
            let e = ids[&o.id];
            if let Some(link) = &o.link {
                w.insert(e, Link(ids[link])).unwrap();
            }
            let mut refs = Bindings::default();
            for c in &o.components {
                if !self.enabled.contains(&c.kind()) {
                    return Err(Invalid("unregistered component"));
                }
                match c {
                    Component::Transform {
                        position,
                        rotation,
                        scale,
                    } => {
                        w.insert(
                            e,
                            Transform2D {
                                translation: (*position).into(),
                                rotation: *rotation,
                                scale: (*scale).into(),
                            },
                        )
                        .unwrap();
                    }
                    Component::Camera { position, zoom } => {
                        let mut camera = Camera2D::default();
                        camera.position = (*position).into();
                        camera.set_zoom(*zoom).map_err(|_| Invalid("zoom"))?;
                        w.insert(e, camera).unwrap();
                        if w.resource::<Camera2D>().is_none() {
                            w.insert_resource(camera);
                        }
                    }
                    Component::Sprite {
                        image,
                        size,
                        tint,
                        anchor,
                        flip,
                        order,
                        visible,
                    } => {
                        let mut sprite = Sprite::new(refs.image(assets, image)?);
                        sprite.size = (*size).into();
                        sprite.tint = *tint;
                        sprite.anchor = (*anchor).into();
                        [sprite.flip_x, sprite.flip_y] = *flip;
                        sprite.order = *order;
                        sprite.visible = *visible;
                        w.insert(e, sprite).unwrap();
                    }
                    Component::Collider {
                        center,
                        shape,
                        fixed,
                        trigger,
                        layer,
                        mask,
                    } => {
                        let mut body = Collider::new((*center).into(), shape.runtime())
                            .ok_or(Invalid("shape"))?;
                        body.fixed = *fixed;
                        body.trigger = *trigger;
                        body.layer = *layer;
                        body.mask = *mask;
                        w.insert(e, body).unwrap();
                    }
                    Component::Animation {
                        frames,
                        mode,
                        speed,
                        reverse,
                    } => {
                        let mut clip = vec![];
                        for (image, ticks) in frames {
                            clip.push(AnimationFrame {
                                texture: refs.image(assets, image)?,
                                ticks: *ticks,
                            });
                        }
                        let mut player = AnimationPlayer::new(
                            AnimationClip::new(clip).ok_or(Invalid("clip"))?,
                            match mode {
                                Mode::Loop => Playback::Loop,
                                Mode::Once => Playback::Once,
                                Mode::PingPong => Playback::PingPong,
                            },
                        );
                        player.set_reverse(*reverse);
                        player.speed_percent = *speed;
                        w.insert(e, player).unwrap();
                    }
                    Component::Tilemap { path } => {
                        let h = assets.load::<TileMap>(path)?;
                        w.insert(e, h).unwrap();
                    }
                }
            }
            w.insert(e, refs).unwrap();
        }
        Ok(w)
    }
}
#[derive(Default)]
struct Bindings(Vec<AssetHandle<Texture>>);
impl Bindings {
    fn image(&mut self, a: &mut AssetServer, path: &str) -> Result<Texture> {
        let h = a.load::<Texture>(path)?;
        let t = a.get(&h)?.clone();
        self.0.push(h);
        Ok(t)
    }
}
pub struct SceneManager {
    pub loader: SceneLoader,
    active: Option<Scene>,
}
impl Default for SceneManager {
    fn default() -> Self {
        Self {
            loader: SceneLoader::standard(),
            active: None,
        }
    }
}
impl SceneManager {
    pub fn active(&self) -> Option<&Scene> {
        self.active.as_ref()
    }
    pub fn switch(&mut self, world: &mut World, assets: &mut AssetServer, s: Scene) -> Result<()> {
        let next = self.loader.build(&s, assets)?;
        *world = next;
        self.active = Some(s);
        Ok(())
    }
    pub fn unload(&mut self, w: &mut World) {
        *w = World::default();
        self.active = None;
    }
    /// Capture supported authored components and live values, excluding playback progress.
    pub fn capture(&self, w: &World) -> Result<Scene> {
        let mut s = self.active.clone().ok_or(Invalid("inactive scene"))?;
        let ids: BTreeMap<_, _> = w.query::<ObjectId>().map(|(e, id)| (id, e)).collect();
        for o in &mut s.objects {
            let e = *ids.get(&o.id).ok_or(Invalid("missing object"))?;
            o.name = w.get::<ObjectName>(e).ok_or(Invalid("name"))?.clone();
            o.link = w
                .get::<Link>(e)
                .map(|l| {
                    w.get::<ObjectId>(l.0)
                        .cloned()
                        .ok_or(Invalid("missing link"))
                })
                .transpose()?;
            for c in &mut o.components {
                match c {
                    Component::Transform {
                        position,
                        rotation,
                        scale,
                    } => {
                        let t = w.get::<Transform2D>(e).ok_or(Invalid("transform"))?;
                        *position = t.translation.into();
                        *rotation = t.rotation;
                        *scale = t.scale.into();
                    }
                    Component::Camera { position, zoom } => {
                        let cam = w.get::<Camera2D>(e).ok_or(Invalid("camera"))?;
                        *position = cam.position.into();
                        *zoom = cam.zoom();
                    }
                    Component::Sprite {
                        size,
                        anchor,
                        tint,
                        order,
                        flip,
                        visible,
                        ..
                    } => {
                        let v = w.get::<Sprite>(e).ok_or(Invalid("sprite"))?;
                        *size = v.size.into();
                        *anchor = v.anchor.into();
                        *tint = v.tint;
                        *order = v.order;
                        *flip = [v.flip_x, v.flip_y];
                        *visible = v.visible;
                    }
                    Component::Collider {
                        center,
                        shape,
                        fixed,
                        trigger,
                        layer,
                        mask,
                    } => {
                        let b = w.get::<Collider>(e).ok_or(Invalid("collider"))?;
                        *center = b.center.into();
                        *shape = match b.shape() {
                            Shape::Circle { radius } => Geometry::Circle(radius),
                            Shape::Aabb { half } => Geometry::Box(half.into()),
                        };
                        *fixed = b.fixed;
                        *trigger = b.trigger;
                        *layer = b.layer;
                        *mask = b.mask;
                    }
                    Component::Animation { speed, .. } => {
                        *speed = w
                            .get::<AnimationPlayer>(e)
                            .ok_or(Invalid("animation"))?
                            .speed_percent
                    }
                    Component::Tilemap { .. } => {
                        w.get::<AssetHandle<TileMap>>(e).ok_or(Invalid("map"))?;
                    }
                }
            }
        }
        s.validate()?;
        Ok(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const GALLERY: &[u8] = include_bytes!("../../orvett/assets/gallery.scene.json");
    fn server() -> AssetServer {
        AssetServer::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../orvett/assets")).unwrap()
    }
    #[test]
    fn stable_links_and_roundtrip_with_live_edits() {
        let mut m = SceneManager::default();
        let mut w = World::default();
        let mut a = server();
        let scene = SceneLoader::parse(GALLERY).unwrap();
        m.switch(&mut w, &mut a, scene.clone()).unwrap();
        let e = w.query::<Link>().next().unwrap().1.0;
        assert_eq!(w.get::<ObjectId>(e).unwrap().0, "hero");
        assert!(
            w.get::<Sprite>(e)
                .unwrap()
                .texture
                .shares_pixels(&w.get::<AnimationPlayer>(e).unwrap().frame().texture)
        );
        assert_eq!(
            SceneSerializer::encode(&scene).unwrap(),
            SceneSerializer::encode(&m.capture(&w).unwrap()).unwrap()
        );
        w.get_mut::<Transform2D>(e).unwrap().translation.x = 42.;
        let json = SceneSerializer::encode(&m.capture(&w).unwrap()).unwrap();
        for _ in 0..32 {
            m.switch(&mut w, &mut a, SceneLoader::parse(json.as_bytes()).unwrap())
                .unwrap();
            assert!(!w.contains(e));
            assert_eq!(
                w.query::<Transform2D>().next().unwrap().1.translation.x,
                42.
            );
            assert_eq!(a.stats().count, 2);
        }
        m.unload(&mut w);
        a.collect();
        assert_eq!(a.stats().count, 0);
    }
    #[test]
    fn failed_switch_keeps_live_entities() {
        let mut w = World::default();
        let mut a = server();
        let sentinel = w.spawn();
        let mut m = SceneManager::default();
        let s = std::str::from_utf8(GALLERY).unwrap();
        for bad in [
            s.replace("\"version\":1", "\"version\":2"),
            s.replace("\"id\":\"camera\"", "\"id\":\"hero\""),
            s.replace("\"link\":\"hero\"", "\"link\":\"missing\""),
            s.replace("\"zoom\":1", "\"zoom\":0"),
            "{".into(),
        ] {
            assert!(SceneLoader::parse(bad.as_bytes()).is_err());
        }
        let missing =
            SceneLoader::parse(s.replace("checker.png", "absent.png").as_bytes()).unwrap();
        assert!(m.switch(&mut w, &mut a, missing).is_err());
        m.loader = SceneLoader::default();
        assert!(
            m.switch(&mut w, &mut a, SceneLoader::parse(GALLERY).unwrap())
                .is_err()
        );
        assert!(w.contains(sentinel));
    }
}
