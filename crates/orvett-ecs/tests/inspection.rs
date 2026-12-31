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
