use orvett::prelude::*;
use std::{cell::RefCell, rc::Rc, time::Duration};

struct Counter;
impl Plugin for Counter {
    fn build(self, app: &mut App) {
        app.add_system(Stage::Startup, |w, _| {
            w.insert_resource(0_u64);
        })
        .add_system(Stage::FixedUpdate, |w, c| {
            *w.resource_mut::<u64>().unwrap() += 1;
            assert_eq!(w.resource::<u64>(), Some(&c.clock.tick()));
        });
    }
}

#[test]
fn repeated_headless_runs() {
    for _ in 0..10 {
        let mut app = App::default();
        let records = Rc::new(RefCell::new(Vec::new()));
        let sink = records.clone();
        app.set_logger(move |e| sink.borrow_mut().push((e.state, e.frame, e.tick)))
            .add_plugin(Counter);
        assert_eq!(app.state(), Lifecycle::Ready);
        assert_eq!(app.start(), Ok(Lifecycle::Running));
        app.run_ticks(30).unwrap();
        app.run_ticks(70).unwrap();
        app.shutdown().unwrap();
        app.shutdown().unwrap();
        assert_eq!(app.world().resource::<u64>(), Some(&100));
        assert_eq!(app.step(Duration::ZERO), Err(EngineError::Stopped));
        assert_eq!(
            *records.borrow(),
            [(Lifecycle::Running, 0, 0), (Lifecycle::Stopped, 100, 100)]
        );
    }
}

#[test]
fn stage_order_and_exit_during_catch_up() {
    let mut app = App::new(EngineConfig::new(10, 4).unwrap());
    app.set_logger(|_| {})
        .world_mut()
        .insert_resource(String::new());
    for (stage, label) in [
        (Stage::Startup, 'S'),
        (Stage::FixedUpdate, 'A'),
        (Stage::FixedUpdate, 'B'),
        (Stage::Update, 'U'),
        (Stage::Shutdown, 'X'),
    ] {
        app.add_system(stage, move |w, c| {
            w.resource_mut::<String>().unwrap().push(label);
            if label == 'A' && c.clock.tick() == 3 {
                c.request_exit()
            }
        });
    }
    app.step(Duration::ZERO).unwrap();
    app.step(Duration::from_millis(200)).unwrap();
    assert_eq!(app.step(Duration::MAX), Ok(Lifecycle::Stopped));
    app.shutdown().unwrap();
    assert_eq!(app.world().resource::<String>().unwrap(), "SUABABUABX");
    assert_eq!(app.clock().tick(), 3);
}

#[test]
fn startup_exit_skips_frame() {
    let mut app = App::default();
    app.set_logger(|_| {})
        .add_system(Stage::Startup, |_, c| c.request_exit())
        .add_system(Stage::Update, |_, _| panic!())
        .add_system(Stage::Shutdown, |w, _| {
            w.insert_resource(true);
        });
    assert_eq!(app.run_ticks(20), Ok(Lifecycle::Stopped));
    assert_eq!(app.clock().frame(), 0);
    assert_eq!(app.world().resource::<bool>(), Some(&true));
}

#[test]
fn stop_before_start() {
    let mut app = App::default();
    app.set_logger(|_| {})
        .add_system(Stage::Shutdown, |_, _| panic!());
    app.shutdown().unwrap();
    assert_eq!(app.start(), Err(EngineError::Stopped));
}
