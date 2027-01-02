use orvett_collision::*;
use orvett_ecs::{Entity, World};
const BOX: Shape = Shape::Aabb { half: Vec2::ONE };
const BALL: Shape = Shape::Circle { radius: 1. };
fn add(w: &mut World, p: Vec2, s: Shape) -> Entity {
    let e = w.spawn();
    w.insert(e, Collider::new(p, s).unwrap()).unwrap();
    e
}
fn pos(w: &World, e: Entity) -> Vec2 {
    w.get::<Collider>(e).unwrap().center
}
#[test]
fn boundaries_and_corners() {
    for (a, b) in [(BOX, BOX), (BOX, BALL), (BALL, BALL), (BALL, BOX)] {
        let c = Collider::new(Vec2::ZERO, a).unwrap();
        assert_eq!(
            c.contact(Collider::new(Vec2::X * 2., b).unwrap()),
            Some((-Vec2::X, 0.))
        );
        assert!(
            c.contact(Collider::new(Vec2::splat(2.), b).unwrap())
                .is_some()
                == matches!((a, b), (Shape::Aabb { .. }, Shape::Aabb { .. }))
        );
    }
}
#[test]
fn filters_stay_and_despawn() {
    let mut w = World::default();
    let a = add(&mut w, Vec2::ZERO, BOX);
    let b = add(&mut w, Vec2::X, BALL);
    let mut c = Contacts::default();
    w.get_mut::<Collider>(a).unwrap().mask = 2;
    assert!(c.update(&w).is_empty());
    w.get_mut::<Collider>(b).unwrap().layer = 2;
    for phase in [Phase::Enter, Phase::Stay] {
        assert_eq!(
            c.update(&w),
            [ContactEvent {
                pair: (a, b),
                phase
            }]
        );
    }
    w.despawn(b);
    assert_eq!(
        c.update(&w),
        [ContactEvent {
            pair: (a, b),
            phase: Phase::Exit
        }]
    );
    assert!(c.update(&w).is_empty());
}
#[test]
fn sweep_slide_and_stop_reproducibly() {
    for shape in [BOX, BALL] {
        for _ in 0..2 {
            let mut w = World::default();
            let e = add(&mut w, Vec2::ZERO, shape);
            let sensor = add(&mut w, Vec2::new(2., 1.), BALL);
            w.get_mut::<Collider>(sensor).unwrap().trigger = true;
            add(
                &mut w,
                Vec2::new(6., 0.),
                Shape::Aabb {
                    half: Vec2::new(1., 100.),
                },
            );
            add(
                &mut w,
                Vec2::new(0., 10.),
                Shape::Aabb {
                    half: Vec2::new(100., 1.),
                },
            );
            let m = move_kinematic(&mut w, e, Vec2::new(2000., 1000.)).unwrap();
            assert!(m.blocked && !m.exhausted);
            assert_eq!(m.triggers, [sensor]);
            assert!(pos(&w, e).abs_diff_eq(Vec2::new(4., 8.), 0.001));
        }
    }
}
#[test]
fn recover_overlap_even_when_stationary() {
    let mut w = World::default();
    let e = add(&mut w, Vec2::ZERO, BALL);
    add(&mut w, Vec2::ZERO, BOX);
    assert!(move_kinematic(&mut w, e, Vec2::ZERO).unwrap().blocked);
    assert_eq!(pos(&w, e), Vec2::X * 2.);
    assert!(!move_kinematic(&mut w, e, Vec2::ZERO).unwrap().blocked);
}
#[test]
fn circular_sweep_and_fast_trigger() {
    let mut w = World::default();
    let e = add(&mut w, Vec2::ZERO, BALL);
    let s = add(&mut w, Vec2::X * 10., BALL);
    w.get_mut::<Collider>(s).unwrap().trigger = true;
    add(&mut w, Vec2::X * 90., BALL);
    let m = move_kinematic(&mut w, e, Vec2::X * 10000.).unwrap();
    assert_eq!(m.triggers, [s]);
    assert!((pos(&w, e).x - 88.).abs() < 0.001);
}
#[test]
#[ignore = "manual CPU timing"]
fn sweep_cost() {
    use std::time::Instant;
    for n in [100, 1000, 10000] {
        let mut w = World::default();
        let mut c = Contacts::default();
        for i in 0..n {
            add(
                &mut w,
                Vec2::new((i % 100) as f32 * 4., (i / 100) as f32 * 4.),
                BALL,
            );
        }
        c.update(&w);
        let mut samples = [0; 11];
        for v in &mut samples {
            let t = Instant::now();
            assert!(c.update(&w).is_empty());
            *v = t.elapsed().as_nanos();
        }
        samples.sort();
        let items: Vec<_> = w.query::<Collider>().map(|(_, c)| *c).collect();
        let t = Instant::now();
        for (i, a) in items.iter().enumerate() {
            assert!(items[i + 1..].iter().all(|b| a.contact(*b).is_none()));
        }
        println!(
            "colliders {n} sweep_ns {} all_pairs_ns {}",
            samples[5],
            t.elapsed().as_nanos()
        );
    }
}

#[test]
fn tiny_initial_overlap_cannot_tunnel_and_tile_seams_allow_sliding() {
    let mut w = World::default();
    let e = add(&mut w, Vec2::new(-1.999999, 0.), BOX);
    add(&mut w, Vec2::ZERO, BOX);
    assert!(move_kinematic(&mut w, e, Vec2::X * 40.).unwrap().blocked);
    assert_eq!(pos(&w, e).x, -2.);
    add(&mut w, Vec2::new(0., 2.), BOX);
    move_kinematic(&mut w, e, Vec2::Y * 5.).unwrap();
    assert_eq!(pos(&w, e), Vec2::new(-2., 5.));
}

#[test]
fn freezing_both_bodies_emits_one_exit() {
    let mut w = World::default();
    let a = add(&mut w, Vec2::ZERO, BOX);
    let b = add(&mut w, Vec2::X, BALL);
    let mut c = Contacts::default();
    assert_eq!(c.update(&w)[0].phase, Phase::Enter);
    for e in [a, b] {
        w.get_mut::<Collider>(e).unwrap().fixed = true;
    }
    assert_eq!(
        c.update(&w),
        [ContactEvent {
            pair: (a, b),
            phase: Phase::Exit
        }]
    );
    assert!(c.update(&w).is_empty());
}
