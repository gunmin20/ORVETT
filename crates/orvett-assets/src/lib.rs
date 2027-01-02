//! Typed CPU assets rooted in a project directory.
use orvett_render::{AtlasRegion, Texture, TextureAtlas};
use orvett_tilemap::TileMap;
use std::{
    any::{Any, TypeId},
    collections::HashMap,
    io::Read,
    marker::PhantomData,
    path::{Component, Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AssetId(u64);
#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct AssetPath(String);
impl AssetPath {
    pub fn new(s: &str) -> Result<Self> {
        if s.is_empty()
            || s.contains(['\\', ':', '\0'])
            || s.split('/').any(|x| x.is_empty() || x == "." || x == "..")
            || Path::new(s)
                .components()
                .any(|c| !matches!(c, Component::Normal(_)))
        {
            return Err(AssetError::Path);
        }
        Ok(Self(s.to_owned()))
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
#[derive(Debug)]
pub enum AssetError {
    Path,
    Io(std::io::Error),
    Decode(String),
    InvalidHandle,
    TooLarge,
}
impl std::fmt::Display for AssetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "asset error {self:?}")
    }
}
impl std::error::Error for AssetError {}
impl From<std::io::Error> for AssetError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}
type Result<T> = std::result::Result<T, AssetError>;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssetState {
    Loaded,
    Failed,
    Unloaded,
}
pub trait AssetLoader: Sized + 'static {
    fn decode(bytes: Vec<u8>, server: &mut AssetServer) -> Result<Self>;
    fn bytes(&self) -> usize;
}
#[derive(Debug)]
pub struct AssetHandle<T> {
    id: AssetId,
    lease: Arc<()>,
    kind: PhantomData<T>,
}
impl<T> Clone for AssetHandle<T> {
    fn clone(&self) -> Self {
        Self {
            id: self.id,
            lease: self.lease.clone(),
            kind: PhantomData,
        }
    }
}
impl<T> AssetHandle<T> {
    pub fn id(&self) -> AssetId {
        self.id
    }
}
type Key = (TypeId, AssetPath);
struct Entry {
    key: Key,
    data: Box<dyn Any>,
    lease: Arc<()>,
    bytes: usize,
}
#[derive(Default)]
pub struct AssetStorage {
    entries: HashMap<AssetId, Entry>,
    ids: HashMap<Key, AssetId>,
}
#[derive(Debug, Default, PartialEq, Eq)]
pub struct AssetStats {
    pub count: usize,
    pub payload_bytes: usize,
    pub reads: u64,
}
pub struct AssetServer {
    root: PathBuf,
    storage: AssetStorage,
    reads: u64,
    failed: std::collections::HashSet<Key>,
}
impl AssetServer {
    pub fn new(root: impl AsRef<Path>) -> Result<Self> {
        let root = root.as_ref().canonicalize()?;
        if !root.is_dir() {
            return Err(AssetError::Path);
        }
        Ok(Self {
            root,
            storage: Default::default(),
            reads: 0,
            failed: Default::default(),
        })
    }
    fn read<T: AssetLoader>(&mut self, path: &AssetPath) -> Result<T> {
        let p = self.root.join(&path.0).canonicalize()?;
        if !p.starts_with(&self.root) || !p.is_file() {
            return Err(AssetError::Path);
        }
        const MAX: u64 = 64 * 1024 * 1024;
        let mut data = vec![];
        self.reads += 1;
        std::fs::File::open(p)?
            .take(MAX + 1)
            .read_to_end(&mut data)?;
        if data.len() as u64 > MAX {
            return Err(AssetError::TooLarge);
        }
        T::decode(data, self)
    }
    pub fn load<T: AssetLoader>(&mut self, path: &str) -> Result<AssetHandle<T>> {
        let key = (TypeId::of::<T>(), AssetPath::new(path)?);
        let id = if let Some(&id) = self.storage.ids.get(&key) {
            id
        } else {
            let data = match self.read::<T>(&key.1) {
                Ok(v) => v,
                Err(e) => {
                    if self.failed.len() < 1024 {
                        self.failed.insert(key);
                    }
                    return Err(e);
                }
            };
            self.failed.remove(&key);
            static NEXT: AtomicU64 = AtomicU64::new(1);
            let id = AssetId(NEXT.fetch_add(1, Ordering::Relaxed));
            self.storage.ids.insert(key.clone(), id);
            self.storage.entries.insert(
                id,
                Entry {
                    key,
                    lease: Arc::new(()),
                    bytes: data.bytes(),
                    data: Box::new(data),
                },
            );
            id
        };
        Ok(AssetHandle {
            id,
            lease: self.storage.entries[&id].lease.clone(),
            kind: PhantomData,
        })
    }
    pub fn state<T: AssetLoader>(&self, path: &str) -> AssetState {
        let Ok(p) = AssetPath::new(path) else {
            return AssetState::Failed;
        };
        let k = (TypeId::of::<T>(), p);
        if self.storage.ids.contains_key(&k) {
            AssetState::Loaded
        } else if self.failed.contains(&k) {
            AssetState::Failed
        } else {
            AssetState::Unloaded
        }
    }
    pub fn get<T: 'static>(&self, h: &AssetHandle<T>) -> Result<&T> {
        self.storage
            .entries
            .get(&h.id)
            .and_then(|e| e.data.downcast_ref())
            .ok_or(AssetError::InvalidHandle)
    }
    pub fn reload<T: AssetLoader>(&mut self, h: &AssetHandle<T>) -> Result<()> {
        let key = self
            .storage
            .entries
            .get(&h.id)
            .ok_or(AssetError::InvalidHandle)?
            .key
            .clone();
        let data = self.read::<T>(&key.1)?;
        let e = self
            .storage
            .entries
            .get_mut(&h.id)
            .ok_or(AssetError::InvalidHandle)?;
        e.bytes = data.bytes();
        e.data = Box::new(data);
        Ok(())
    }
    pub fn unload<T>(&mut self, h: &AssetHandle<T>) -> bool {
        if let Some(e) = self.storage.entries.remove(&h.id) {
            self.storage.ids.remove(&e.key);
            true
        } else {
            false
        }
    }
    pub fn collect(&mut self) {
        // Release atlas views before deciding whether a backing image is still shared.
        for images in [false, true] {
            self.storage.entries.retain(|_, e| {
                if e.data.is::<Texture>() != images {
                    return true;
                }
                let keep = Arc::strong_count(&e.lease) > 1
                    || e.data
                        .downcast_ref::<Texture>()
                        .is_some_and(Texture::has_shared_pixels);
                if !keep {
                    self.storage.ids.remove(&e.key);
                }
                keep
            });
        }
        self.failed.clear();
    }
    pub fn stats(&self) -> AssetStats {
        AssetStats {
            reads: self.reads,
            count: self.storage.entries.len(),
            payload_bytes: self.storage.entries.values().map(|e| e.bytes).sum(),
        }
    }
}
fn decode(e: impl std::fmt::Display) -> AssetError {
    AssetError::Decode(e.to_string())
}
impl AssetLoader for Vec<u8> {
    fn decode(b: Vec<u8>, _: &mut AssetServer) -> Result<Self> {
        Ok(b)
    }
    fn bytes(&self) -> usize {
        self.len()
    }
}
impl AssetLoader for String {
    fn decode(b: Vec<u8>, _: &mut AssetServer) -> Result<Self> {
        Self::from_utf8(b).map_err(decode)
    }
    fn bytes(&self) -> usize {
        self.len()
    }
}
#[derive(Debug)]
pub struct ShaderSource(pub String);
impl AssetLoader for ShaderSource {
    fn decode(b: Vec<u8>, _: &mut AssetServer) -> Result<Self> {
        let s = String::from_utf8(b).map_err(decode)?;
        if s.trim().is_empty() {
            return Err(decode("empty shader"));
        }
        Ok(Self(s))
    }
    fn bytes(&self) -> usize {
        self.0.len()
    }
}
impl AssetLoader for TileMap {
    fn decode(b: Vec<u8>, _: &mut AssetServer) -> Result<Self> {
        TileMap::from_json(&b).map_err(decode)
    }
    fn bytes(&self) -> usize {
        self.config().width as usize * self.config().height as usize * self.layers().len()
    }
}
impl AssetLoader for Texture {
    fn decode(b: Vec<u8>, _: &mut AssetServer) -> Result<Self> {
        Texture::png(&b).map_err(decode)
    }
    fn bytes(&self) -> usize {
        self.pixels().len()
    }
}
#[derive(serde::Deserialize)]
struct AtlasFile {
    image: String,
    regions: Vec<[u32; 4]>,
}
impl AssetLoader for TextureAtlas {
    fn decode(b: Vec<u8>, s: &mut AssetServer) -> Result<Self> {
        if b.len() > 1024 * 1024 {
            return Err(AssetError::TooLarge);
        }
        let file: AtlasFile = serde_json::from_slice(&b).map_err(decode)?;
        let h = s.load::<Texture>(&file.image)?;
        let regions: Vec<_> = file
            .regions
            .into_iter()
            .map(|[x, y, w, h]| AtlasRegion {
                origin: [x, y],
                size: [w, h],
            })
            .collect();
        TextureAtlas::new(s.get(&h)?, &regions).ok_or_else(|| decode("invalid atlas regions"))
    }
    fn bytes(&self) -> usize {
        self.len() * std::mem::size_of::<Texture>()
    }
}
pub use orvett_render::{Texture as ImageAsset, TextureAtlas as Atlas};
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn typed_cache_atomic_reload_and_collection() {
        let dir = std::env::temp_dir().join(format!("orvett-asset-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("v");
        std::fs::write(&p, "first").unwrap();
        let mut s = AssetServer::new(&dir).unwrap();
        for bad in ["../v", "/v", "C:/v", "./v", "a//b"] {
            assert!(s.load::<String>(bad).is_err())
        }
        let h = s.load::<String>("v").unwrap();
        let h2 = s.load::<String>("v").unwrap();
        assert_eq!(h.id(), h2.id());
        assert_eq!(s.stats().reads, 1);
        let bytes = s.load::<Vec<u8>>("v").unwrap();
        assert_ne!(h.id(), bytes.id());
        let other = AssetServer::new(&dir).unwrap();
        assert!(other.get(&bytes).is_err());
        std::fs::write(&p, [255]).unwrap();
        assert!(s.reload(&h).is_err());
        assert_eq!(s.get(&h).unwrap(), "first");
        std::fs::write(&p, "next").unwrap();
        s.reload(&h).unwrap();
        assert_eq!(s.get(&h2).unwrap(), "next");
        assert!(s.unload(&h));
        assert!(s.get(&h2).is_err());
        assert!(s.load::<Texture>("v").is_err());
        assert_eq!(s.state::<Texture>("v"), AssetState::Failed);
        drop(bytes);
        s.collect();
        assert_eq!(s.stats().payload_bytes, 0);
        std::fs::remove_file(p).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn image_and_atlas_share_a_single_decode() {
        let mut s =
            AssetServer::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../orvett/assets")).unwrap();
        let a = s.load::<TextureAtlas>("checker.atlas.json").unwrap();
        let i = s.load::<Texture>("checker.png").unwrap();
        assert!(
            s.get(&a)
                .unwrap()
                .frame(0)
                .unwrap()
                .shares_pixels(s.get(&i).unwrap())
        );
        assert_eq!(s.stats().reads, 2);
        drop(i);
        s.collect();
        assert_eq!(s.stats().count, 2);
        drop(a);
        s.collect();
        assert_eq!(s.stats().count, 0);
    }
}
