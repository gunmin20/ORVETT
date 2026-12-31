use orvett_ecs::World;

#[test]
fn pair_queries_keep_slot_order_and_types_after_reuse() {
    let mut world = World::default();
    let mut entities: Vec<_> = (0..101).map(|_| world.spawn()).collect();
    for (i, &e) in entities.iter().enumerate() {
        world.insert(e, i).unwrap();
        world.insert(e, true).unwrap();
    }
    // Refill recycled slots in reverse order with different component sets.
    for &e in &entities {
        assert!(world.despawn(e));
    }
    for (i, e) in entities.iter_mut().enumerate().rev() {
        *e = world.spawn();
        if i % 3 != 0 {
            world.insert(*e, i).unwrap();
        }
        if i % 10 == 0 {
            world.insert(*e, false).unwrap();
        }
    }
    let expected: Vec<_> = entities
        .iter()
        .copied()
        .enumerate()
        .filter(|(i, _)| i % 3 != 0 && i % 10 == 0)
        .map(|(i, e)| (e, i, false))
        .collect();
    assert_eq!(
        world
            .query_pair::<usize, bool>()
            .map(|(e, &i, &b)| (e, i, b))
            .collect::<Vec<_>>(),
        expected
    );
    assert_eq!(
        world
            .query_pair::<bool, usize>()
            .map(|(e, &b, &i)| (e, i, b))
            .collect::<Vec<_>>(),
        expected
    );
}

#[test]
fn absent_empty_and_same_type_columns() {
    let mut w = World::default();
    let e = w.spawn();
    w.insert(e, 42).unwrap();
    assert_eq!(w.query_pair::<i32, bool>().count(), 0);
    assert_eq!(w.query_pair::<bool, i32>().count(), 0);
    w.register::<bool>();
    assert_eq!(w.query_pair::<i32, bool>().count(), 0);
    assert_eq!(
        w.query_pair::<i32, i32>().collect::<Vec<_>>(),
        [(e, &42, &42)]
    );
}

#[test]
fn equal_length_columns_can_have_different_keys() {
    let mut world = World::default();
    let ids: Vec<_> = (0..10).map(|_| world.spawn()).collect();
    for i in [0, 1, 4, 5, 7, 9] {
        world.insert(ids[i], i).unwrap();
    }
    for i in [1, 2, 3, 5, 6, 8] {
        world.insert(ids[i], true).unwrap();
    }
    let mut pairs = world.query_pair::<usize, bool>();
    assert_eq!(pairs.next(), Some((ids[1], &1, &true)));
    assert_eq!(pairs.next(), Some((ids[5], &5, &true)));
    assert_eq!(pairs.next(), None);
    assert_eq!(pairs.next(), None);
    assert_eq!(world.query_pair::<bool, usize>().count(), 2);
}

#[test]
fn every_five_entity_subset_matches_direct_lookup() {
    for a in 0..32 {
        for b in 0..32 {
            let mut world = World::default();
            let ids: Vec<_> = (0..5).map(|_| world.spawn()).collect();
            for (i, &e) in ids.iter().enumerate() {
                if a & (1 << i) != 0 {
                    world.insert(e, i).unwrap();
                }
                if b & (1 << i) != 0 {
                    world.insert(e, -(i as i32)).unwrap();
                }
            }
            let expected = ids
                .iter()
                .filter_map(|&e| Some((e, world.get::<usize>(e)?, world.get::<i32>(e)?)));
            assert!(world.query_pair::<usize, i32>().eq(expected), "a={a} b={b}");
        }
    }
}
