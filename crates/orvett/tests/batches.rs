use orvett::prelude::*;
use std::time::Duration;

fn counter() -> App {
    let mut app = App::new(EngineConfig::new(10, 4).unwrap());
    app.set_logger(|_| {})
        .add_system(Stage::Startup, |w, _| {
            w.insert_resource(Vec::<u64>::new());
        })
        .add_system(Stage::FixedUpdate, |w, ctx| {
            w.resource_mut::<Vec<u64>>().unwrap().push(ctx.clock.tick());
        });
    app
}

#[test]
fn rejected_registration_between_batches_preserves_tick_history() -> Result<(), EngineError> {
    let mut reference = counter();
    let mut split = counter();
    reference.run_ticks(12)?;
    split.run_ticks(3)?;
    let result = split.try_add_system(Stage::FixedUpdate, |w, _| {
        w.resource_mut::<Vec<u64>>().unwrap().clear();
    });
    assert_eq!(
        result.err(),
        Some(RegistrationError::System {
            stage: Stage::FixedUpdate,
            state: Lifecycle::Running,
        })
    );
    for ticks in [0, 1, 5, 3] {
        split.run_ticks(ticks)?;
    }
    assert_eq!(
        split.world().resource::<Vec<u64>>(),
        reference.world().resource::<Vec<u64>>()
    );
    assert_eq!(split.clock().tick(), 12);
    split.shutdown()?;
    reference.shutdown()
}

#[test]
fn mixed_manual_and_batch_steps_keep_fractional_carry() -> Result<(), EngineError> {
    let mut app = counter();
    app.step(Duration::from_millis(75))?;
    app.run_ticks(6)?;
    app.step(Duration::from_millis(325))?;
    assert_eq!(app.clock().diagnostics().executed, 4);
    assert_eq!(app.clock().remainder(), Duration::ZERO);
    assert_eq!(
        app.world().resource::<Vec<u64>>().unwrap(),
        &(1..=10).collect::<Vec<_>>()
    );
    app.shutdown()
}

#[test]
fn early_exit_does_not_execute_the_rest_of_a_batch() -> Result<(), EngineError> {
    let mut app = counter();
    app.add_system(Stage::FixedUpdate, |_, ctx| {
        if ctx.clock.tick() == 4 {
            ctx.request_exit();
        }
    });
    app.run_ticks(3)?;
    assert_eq!(app.run_ticks(100)?, Lifecycle::Stopped);
    assert_eq!(app.run_ticks(1), Err(EngineError::Stopped));
    assert_eq!(app.world().resource::<Vec<u64>>().unwrap(), &[1, 2, 3, 4]);
    assert_eq!(app.clock().diagnostics().cancelled, 0);
    Ok(())
}
