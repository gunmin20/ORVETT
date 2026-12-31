use orvett::prelude::*;
use std::time::Duration;

#[test]
fn shutdown_observes_cancelled_steps_separately_from_dropped_backlog() {
    let mut app = App::new(EngineConfig::new(10, 4).unwrap());
    app.set_logger(|_| {})
        .add_system(Stage::FixedUpdate, |_, ctx| {
            let d = ctx.clock.diagnostics();
            assert_eq!(d.executed + d.pending, 4);
            if d.executed == 2 {
                ctx.request_exit();
            }
        })
        .add_system(Stage::Shutdown, |w, ctx| {
            w.insert_resource(ctx.clock.diagnostics());
        });
    app.step(Duration::from_millis(75)).unwrap();
    assert_eq!(app.clock().diagnostics(), FrameDiagnostics::default());
    assert_eq!(app.step(Duration::from_millis(850)), Ok(Lifecycle::Stopped));
    let expected = FrameDiagnostics {
        due: 9,
        executed: 2,
        dropped: 5,
        cancelled: 2,
        pending: 0,
    };
    assert_eq!(app.world().resource::<FrameDiagnostics>(), Some(&expected));
    assert_eq!(app.clock().remainder(), Duration::from_millis(25));
    app.shutdown().unwrap();
    assert_eq!(app.run_ticks(1), Err(EngineError::Stopped));
    assert_eq!(app.clock().diagnostics(), expected);
}

#[test]
fn explicit_batches_do_not_lose_ticks_or_inherit_drops() {
    let mut app = App::new(EngineConfig::new(10, 1).unwrap());
    app.set_logger(|_| {}).add_system(Stage::Update, |_, ctx| {
        if ctx.clock.frame() > 1 {
            assert_eq!(
                ctx.clock.diagnostics(),
                FrameDiagnostics {
                    due: 1,
                    executed: 1,
                    ..Default::default()
                }
            );
        }
    });
    app.step(Duration::from_millis(345)).unwrap();
    assert_eq!(app.clock().diagnostics().dropped, 2);
    app.run_ticks(0).unwrap();
    assert_eq!(app.clock().diagnostics().dropped, 2);
    app.run_ticks(500).unwrap();
    assert_eq!((app.clock().frame(), app.clock().tick()), (501, 501));
    assert_eq!(app.clock().remainder(), Duration::from_millis(45));
    app.shutdown().unwrap();
    assert_eq!(app.clock().diagnostics().cancelled, 0);
}

#[test]
fn startup_exit_has_no_frame_to_cancel() {
    let mut app = App::default();
    app.set_logger(|_| {})
        .add_system(Stage::Startup, |_, ctx| ctx.request_exit());
    assert_eq!(app.step(Duration::MAX), Ok(Lifecycle::Stopped));
    assert_eq!(app.clock().diagnostics(), FrameDiagnostics::default());
}
