use orvett::prelude::*;
use std::time::Duration;

fn failure(stage: Stage, index: usize, message: &str) -> SystemFailure {
    SystemFailure {
        stage,
        index,
        message: message.into(),
    }
}

#[test]
fn fixed_error_cancels_pending_work_and_preserves_all_cleanup_errors() {
    let mut app = App::new(EngineConfig::new(10, 3).unwrap());
    app.set_logger(|_| {})
        .add_system(Stage::FixedUpdate, |_, _| {})
        .add_fallible_system(Stage::FixedUpdate, |_, _| Err("simulation failed"))
        .add_system(Stage::FixedUpdate, |_, _| panic!("must stop on error"))
        .add_system(Stage::Update, |_, _| panic!("must skip update"))
        .add_fallible_system(Stage::Shutdown, |_, _| Err("first cleanup"))
        .add_system(Stage::Shutdown, |w, c| {
            w.insert_resource(c.clock.diagnostics());
        })
        .add_fallible_system(Stage::Shutdown, |_, _| Err("last cleanup"));
    assert_eq!(
        app.step(Duration::from_millis(500)),
        Err(EngineError::Systems(vec![
            failure(Stage::FixedUpdate, 1, "simulation failed"),
            failure(Stage::Shutdown, 0, "first cleanup"),
            failure(Stage::Shutdown, 2, "last cleanup"),
        ]))
    );
    assert_eq!(app.state(), Lifecycle::Stopped);
    assert_eq!(
        app.world().resource::<FrameDiagnostics>(),
        Some(&FrameDiagnostics {
            due: 5,
            executed: 1,
            dropped: 2,
            cancelled: 2,
            pending: 0
        })
    );
    assert_eq!(app.shutdown(), Ok(()));
}

#[test]
fn startup_and_update_errors_end_batches() {
    for stage in [Stage::Startup, Stage::Update] {
        let mut app = App::default();
        app.set_logger(|_| {})
            .add_fallible_system(stage, |_, ctx| {
                ctx.request_exit();
                Err("failed")
            })
            .add_system(Stage::Shutdown, |w, _| {
                w.insert_resource(true);
            });
        assert_eq!(
            app.run_ticks(10),
            Err(EngineError::Systems(vec![failure(stage, 0, "failed")]))
        );
        assert_eq!(app.clock().tick(), u64::from(stage == Stage::Update));
        assert_eq!(app.world().resource::<bool>(), Some(&true));
        assert_eq!(app.start(), Err(EngineError::Stopped));
    }
}

#[test]
fn explicit_shutdown_reports_errors_once() {
    let mut app = App::default();
    app.set_logger(|_| {})
        .add_fallible_system(Stage::Startup, |_, _| Ok::<(), &str>(()))
        .add_fallible_system(Stage::Shutdown, |_, _| Err("cleanup"));
    app.start().unwrap();
    assert_eq!(
        app.shutdown(),
        Err(EngineError::Systems(vec![failure(
            Stage::Shutdown,
            0,
            "cleanup"
        )]))
    );
    assert_eq!(app.shutdown(), Ok(()));
    assert_eq!(app.state(), Lifecycle::Stopped);
}
