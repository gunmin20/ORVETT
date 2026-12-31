use orvett_ecs::{World, WorldStats};

#[test]
fn counts_follow_registration_replacement_and_removal() {
    let mut world = World::default();
    assert_eq!(world.stats(), WorldStats::default());
    assert_eq!(world.component_count::<u8>(), None);
    world.register::<u8>();
    world.register::<u8>();
    assert_eq!(world.component_count::<u8>(), Some(0));
    let e = world.spawn();
    world.insert(e, 1u8).unwrap();
    world.insert(e, 2u8).unwrap();
    world.insert(e, true).unwrap();
    world.insert_resource(3u8);
    world.insert_resource(4u8);
    world.insert_resource(false);
    let before = world.stats();
    assert_eq!(
        before,
        WorldStats {
            entities: 1,
            component_types: 2,
            resources: 2
        }
    );
    assert_eq!(world.component_count::<u8>(), Some(1));
    assert_eq!(world.remove::<u8>(e), Some(2));
    assert_eq!(world.remove_resource::<u8>(), Some(4));
    assert_eq!(world.remove_resource::<u8>(), None);
    assert_eq!(world.component_count::<u8>(), Some(0));
    assert_eq!(world.stats().resources, 1);
    assert_eq!(before.resources, 2);
    assert!(world.despawn(e));
    assert_eq!(
        world.stats(),
        WorldStats {
            entities: 0,
            component_types: 2,
            resources: 1
        }
    );
    assert_eq!(world.component_count::<bool>(), Some(0));
}

#[test]
fn stale_and_foreign_handles_do_not_change_counts() {
    let mut a = World::default();
    let mut b = World::default();
    let old = a.spawn();
    let foreign = b.spawn();
    assert!(a.despawn(old));
    let current = a.spawn();
    a.insert(current, 42).unwrap();
    let before = a.stats();
    for invalid in [old, foreign] {
        assert!(!a.despawn(invalid));
        assert!(a.insert(invalid, true).is_err());
        assert_eq!(a.remove::<i32>(invalid), None);
    }
    assert_eq!(a.stats(), before);
    assert_eq!(a.component_count::<i32>(), Some(1));
    assert_eq!(a.component_count::<bool>(), None);
    assert_eq!(
        b.stats(),
        WorldStats {
            entities: 1,
            ..Default::default()
        }
    );
}

#[test]
fn enumerate_metadata_without_reading_or_cloning_values() {
    use std::any::{TypeId, type_name};
    struct Private(String);
    struct Empty;
    let mut world = World::default();
    world.register::<Empty>();
    let e = world.spawn();
    world.insert(e, Private("private payload".into())).unwrap();
    let inspect = |w: &World| {
        let mut columns = w.component_stats();
        assert_eq!(columns.len(), 2);
        let private = columns
            .find(|s| s.type_id == TypeId::of::<Private>())
            .unwrap();
        assert_eq!(private.type_name, type_name::<Private>());
        assert_eq!(private.count, 1);
        assert!(!format!("{private:?}").contains("private payload"));
        assert_eq!(
            w.component_stats()
                .find(|s| s.type_id == TypeId::of::<Empty>())
                .unwrap()
                .count,
            0
        );
    };
    inspect(&world);
    assert_eq!(world.get::<Private>(e).unwrap().0, "private payload");
}

#[test]
fn repeated_churn_matches_live_handles_and_queries() {
    let mut w = World::default();
    let mut ids = Vec::new();
    for round in 0..32 {
        for i in 0..64 {
            let e = w.spawn();
            if (i + round) % 3 == 0 {
                w.insert(e, true).unwrap();
            }
            ids.push(e);
        }
        ids.retain(|&e| {
            if w.get::<bool>(e).is_some() {
                return true;
            }
            assert!(w.despawn(e));
            false
        });
        assert_eq!(w.stats().entities, ids.len());
        assert_eq!(w.component_count::<bool>(), Some(w.query::<bool>().count()));
        assert_eq!(w.component_stats().next().unwrap().count, ids.len());
    }
}
