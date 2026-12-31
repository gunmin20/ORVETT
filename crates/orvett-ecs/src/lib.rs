//! World-scoped generational entities and typed storage.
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

pub struct World {
    id: usize,
    slots: Vec<Slot>,
    free: Vec<usize>,
}

impl Default for World {
    fn default() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let id = NEXT
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
            .expect("world identifiers exhausted");
        Self {
            id,
            slots: Vec::new(),
            free: Vec::new(),
        }
    }
}

impl World {
    pub fn spawn(&mut self) -> Entity {
        let index = self.free.pop().unwrap_or_else(|| {
            self.slots.push(Slot::default());
            self.slots.len() - 1
        });
        let slot = &mut self.slots[index];
        slot.alive = true;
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
        let slot = &mut self.slots[e.index];
        slot.alive = false;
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
        assert_ne!(w.spawn().index, e.index);
    }
}
