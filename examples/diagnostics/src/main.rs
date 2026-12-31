//! Simulate a delayed frame and an early exit without a wall clock.
use orvett::prelude::*;
use std::time::Duration;

fn main() -> Result<(), EngineError> {
    let mut app = App::new(EngineConfig::new(10, 4)?);
    app.add_fallible_system(Stage::FixedUpdate, |world, ctx| {
        let remaining = world.resource_mut::<u32>().ok_or("missing tick budget")?;
        *remaining = remaining.checked_sub(1).ok_or("tick budget exhausted")?;
        if *remaining == 0 {
            ctx.request_exit();
        }
        Ok::<(), &str>(())
    });
    app.world_mut().insert_resource(2_u32);
    // 75 ms carried forward plus 850 ms yields nine intervals and 25 ms.
    app.step(Duration::from_millis(75))?;
    app.step(Duration::from_millis(850))?;
    let counts = app.clock().diagnostics();
    assert_eq!(app.state(), Lifecycle::Stopped);
    assert_eq!(
        counts,
        FrameDiagnostics {
            due: 9,
            executed: 2,
            dropped: 5,
            cancelled: 2,
            pending: 0,
        }
    );
    assert_eq!(app.clock().remainder(), Duration::from_millis(25));
    println!("{counts:?}");
    Ok(())
}
