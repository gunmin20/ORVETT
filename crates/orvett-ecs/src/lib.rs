//! World-scoped generational entities and typed storage.
use std::{
    any::{Any, TypeId},
    collections::{BTreeMap, HashMap},
};

type Column<T> = BTreeMap<Entity, T>;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PairPlan {
    ProbeLeft,
    ProbeRight,
    Merge,
}

impl PairPlan {
    fn select(left: usize, right: usize) -> Self {
        // Both measured sizes favored a merge at 25% and above.
        // Divide the larger size to avoid overflowing on large columns.
        if left.min(right) >= left.max(right).div_ceil(4) {
            Self::Merge
        } else if left < right {
            Self::ProbeRight
        } else {
            Self::ProbeLeft
        }
    }
}

fn pair_iter<'a, A, B>(
    a: &'a Column<A>,
    b: &'a Column<B>,
    plan: PairPlan,
) -> impl Iterator<Item = (Entity, &'a A, &'a B)> {
    use std::cmp::Ordering;
    let mut left = a.iter();
    let mut right = b.iter();
    std::iter::from_fn(move || match plan {
        PairPlan::ProbeRight => left.find_map(|(&e, value)| Some((e, value, b.get(&e)?))),
        PairPlan::ProbeLeft => right.find_map(|(&e, value)| Some((e, a.get(&e)?, value))),
        PairPlan::Merge => {
            // Merge the ordered streams. Only advance the lower key until a match.
            let mut x = left.next()?;
            let mut y = right.next()?;
            loop {
                match x.0.cmp(y.0) {
                    Ordering::Less => x = left.next()?,
                    Ordering::Greater => y = right.next()?,
                    Ordering::Equal => return Some((*x.0, x.1, y.1)),
                }
            }
        }
    })
}

/// Metadata for one registered component column. Contains no component values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ComponentStats {
    /// Runtime identity, unsuitable for persisted data.
    pub type_id: TypeId,
    /// Diagnostic label. Names may collide or change between builds.
    pub type_name: &'static str,
    pub count: usize,
}

trait Store: Any {
    fn stats(&self) -> ComponentStats;
    fn erase(&mut self, entity: Entity);
}
impl<T: 'static> Store for Column<T> {
    fn stats(&self) -> ComponentStats {
        ComponentStats {
            type_id: TypeId::of::<T>(),
            type_name: std::any::type_name::<T>(),
            count: self.len(),
        }
    }

    fn erase(&mut self, entity: Entity) {
        self.remove(&entity);
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct InvalidEntity(pub Entity);
impl std::fmt::Display for InvalidEntity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "invalid entity {:?}", self.0)
    }
}
impl std::error::Error for InvalidEntity {}

impl World {
    fn column<T: 'static>(&self) -> Option<&Column<T>> {
        let store: &dyn Any = self.components.get(&TypeId::of::<T>())?.as_ref();
        store.downcast_ref()
    }
    fn column_mut<T: 'static>(&mut self) -> Option<&mut Column<T>> {
        let store: &mut dyn Any = self.components.get_mut(&TypeId::of::<T>())?.as_mut();
        store.downcast_mut()
    }
    /// Optional pre-registration. Insertion registers a new type automatically.
    pub fn register<T: 'static>(&mut self) {
        self.components
            .entry(TypeId::of::<T>())
            .or_insert_with(|| Box::new(Column::<T>::new()));
    }
    pub fn insert<T: 'static>(&mut self, e: Entity, value: T) -> Result<Option<T>, InvalidEntity> {
        if !self.contains(e) {
            return Err(InvalidEntity(e));
        }
        self.register::<T>();
        Ok(self
            .column_mut::<T>()
            .expect("registered column")
            .insert(e, value))
    }
    pub fn get<T: 'static>(&self, e: Entity) -> Option<&T> {
        self.column()?.get(&e)
    }
    pub fn get_mut<T: 'static>(&mut self, e: Entity) -> Option<&mut T> {
        self.column_mut()?.get_mut(&e)
    }
    pub fn remove<T: 'static>(&mut self, e: Entity) -> Option<T> {
        self.column_mut()?.remove(&e)
    }
    /// Iterates in ascending slot order.
    pub fn query<T: 'static>(&self) -> impl Iterator<Item = (Entity, &T)> {
        self.column::<T>()
            .into_iter()
            .flatten()
            .map(|(&e, v)| (e, v))
    }
    pub fn query_mut<T: 'static>(&mut self) -> impl Iterator<Item = (Entity, &mut T)> {
        self.column_mut::<T>()
            .into_iter()
            .flatten()
            .map(|(&e, v)| (e, v))
    }
    /// Intersect two components in slot order, preserving the requested tuple order.
    pub fn query_pair<A: 'static, B: 'static>(&self) -> impl Iterator<Item = (Entity, &A, &B)> {
        let columns = self.column::<A>().zip(self.column::<B>());
        columns
            .into_iter()
            .flat_map(|(a, b)| pair_iter(a, b, PairPlan::select(a.len(), b.len())))
    }
    pub fn insert_resource<T: 'static>(&mut self, value: T) -> Option<T> {
        self.resources
            .insert(TypeId::of::<T>(), Box::new(value))?
            .downcast()
            .ok()
            .map(|v| *v)
    }
    pub fn resource<T: 'static>(&self) -> Option<&T> {
        self.resources.get(&TypeId::of::<T>())?.downcast_ref()
    }
    pub fn resource_mut<T: 'static>(&mut self) -> Option<&mut T> {
        self.resources.get_mut(&TypeId::of::<T>())?.downcast_mut()
    }
    pub fn remove_resource<T: 'static>(&mut self) -> Option<T> {
        self.resources
            .remove(&TypeId::of::<T>())?
            .downcast()
            .ok()
            .map(|v| *v)
    }
}
use std::sync::atomic::{AtomicUsize, Ordering};

/// Process-local handle. Never persist this as a save-game identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd)]
pub struct Entity {
    world: usize,
    index: usize,
    generation: u64,
}

#[derive(Default)]
struct Slot {
    generation: u64,
    alive: bool,
}

/// Point-in-time counts, independent of subsequent changes to the world.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct WorldStats {
    /// Live entities, including those with no components.
    pub entities: usize,
    /// Registered component types, including empty columns.
    pub component_types: usize,
    /// Resource types currently present.
    pub resources: usize,
}

pub struct World {
    live: usize,
    components: HashMap<TypeId, Box<dyn Store>>,
    resources: HashMap<TypeId, Box<dyn Any>>,
    id: usize,
    slots: Vec<Slot>,
    free: Vec<usize>,
}

impl Default for World {
    fn default() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let id = NEXT
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
            .expect("world identifiers exhausted");
        Self {
            id,
            live: 0,
            components: HashMap::new(),
            resources: HashMap::new(),
            slots: Vec::new(),
            free: Vec::new(),
        }
    }
}

impl World {
    /// Read aggregate counts in constant time without allocating.
    pub fn stats(&self) -> WorldStats {
        WorldStats {
            entities: self.live,
            component_types: self.components.len(),
            resources: self.resources.len(),
        }
    }

    /// Inspect all registered columns without visiting values or allocating.
    /// Iteration order is unspecified. Sort by name for display if needed.
    pub fn component_stats(&self) -> impl ExactSizeIterator<Item = ComponentStats> + '_ {
        self.components.values().map(|store| store.stats())
    }

    /// Returns None for an unregistered type and Some(0) for an empty column.
    pub fn component_count<T: 'static>(&self) -> Option<usize> {
        self.column::<T>().map(Column::len)
    }

    pub fn spawn(&mut self) -> Entity {
        let index = self.free.pop().unwrap_or_else(|| {
            self.slots.push(Slot::default());
            self.slots.len() - 1
        });
        let slot = &mut self.slots[index];
        slot.alive = true;
        self.live += 1;
        Entity {
            world: self.id,
            index,
            generation: slot.generation,
        }
    }

    pub fn contains(&self, e: Entity) -> bool {
        e.world == self.id
            && self
                .slots
                .get(e.index)
                .is_some_and(|s| s.alive && s.generation == e.generation)
    }

    pub fn despawn(&mut self, e: Entity) -> bool {
        if !self.contains(e) {
            return false;
        }
        for store in self.components.values_mut() {
            store.erase(e);
        }
        let slot = &mut self.slots[e.index];
        slot.alive = false;
        self.live -= 1;
        // Retire exhausted slots permanently to prevent stale handle revival.
        if let Some(next) = slot.generation.checked_add(1) {
            slot.generation = next;
            self.free.push(e.index);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reused_slot_rejects_old_handle() {
        let mut w = World::default();
        let old = w.spawn();
        assert!(w.contains(old));
        assert!(w.despawn(old));
        let new = w.spawn();
        assert_eq!(old.index, new.index);
        assert_ne!(old, new);
        assert!(!w.despawn(old));
        assert!(w.contains(new));
    }
    #[test]
    fn foreign_handles_are_invalid() {
        let mut a = World::default();
        let mut b = World::default();
        let e = a.spawn();
        let f = b.spawn();
        assert!(!b.despawn(e));
        assert!(!a.contains(f));
        assert!(b.contains(f));
    }
    #[test]
    fn exhausted_slot_is_retired() {
        let mut w = World::default();
        let mut e = w.spawn();
        w.slots[e.index].generation = u64::MAX;
        e.generation = u64::MAX;
        assert!(w.despawn(e));
        assert_eq!(w.stats().entities, 0);
        assert_ne!(w.spawn().index, e.index);
        assert_eq!(w.stats().entities, 1);
    }
    #[test]
    fn components_follow_lifetime() {
        let mut w = World::default();
        let e = w.spawn();
        assert_eq!(w.insert(e, 1), Ok(None));
        w.register::<i32>();
        assert_eq!(w.insert(e, 2), Ok(Some(1)));
        *w.get_mut::<i32>(e).unwrap() += 1;
        assert_eq!(w.remove::<i32>(e), Some(3));
        assert_eq!(w.get::<i32>(e), None);
        w.insert(e, 4).unwrap();
        w.despawn(e);
        let next = w.spawn();
        assert_eq!(w.get::<i32>(next), None);
        assert_eq!(w.insert(e, 5), Err(InvalidEntity(e)));
        assert!(w.get_mut::<i32>(e).is_none());
        assert_eq!(w.query::<i32>().count(), 0);
    }
    #[test]
    fn query_intersection_and_order() {
        let mut w = World::default();
        let a = w.spawn();
        let b = w.spawn();
        w.insert(b, 2).unwrap();
        w.insert(a, 1).unwrap();
        w.insert(b, true).unwrap();
        for (_, v) in w.query_mut::<i32>() {
            *v *= 2
        }
        assert_eq!(w.query::<i32>().collect::<Vec<_>>(), [(a, &2), (b, &4)]);
        assert_eq!(
            w.query_pair::<i32, bool>().collect::<Vec<_>>(),
            [(b, &4, &true)]
        );
        assert_eq!(w.query::<u8>().count(), 0);
    }
    #[test]
    fn resources_are_local() {
        let mut w = World::default();
        w.insert_resource(3);
        *w.resource_mut::<i32>().unwrap() += 1;
        assert_eq!(w.insert_resource(5), Some(4));
        assert_eq!(World::default().resource::<i32>(), None);
        assert_eq!(w.remove_resource::<i32>(), Some(5));
        assert_eq!(w.resource::<i32>(), None);
    }
}

#[cfg(test)]
mod pair_bench;
