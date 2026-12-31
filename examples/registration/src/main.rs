//! Handle late configuration requests without interrupting the simulation.
use orvett::prelude::*;

struct Counter;
impl Plugin for Counter {
    fn build(self, app: &mut App) {
        app.world_mut().insert_resource(0_u64);
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut app = App::default();
    app.try_add_plugin(Counter)?
        .try_add_fallible_system(Stage::FixedUpdate, |world, _| {
            *world.resource_mut::<u64>().ok_or("missing counter")? += 1;
            Ok::<(), &str>(())
        })?;
    app.run_ticks(2)?;

    // A host receives a request to reset the counter after startup.
    let late = app.try_add_system(Stage::Update, |world, _| {
        world.insert_resource(0_u64);
    });
    match late {
        Err(
            error @ RegistrationError::System {
                state: Lifecycle::Running,
                ..
            },
        ) => {
            println!("{error}");
        }
        Err(error) => return Err(error.into()),
        Ok(_) => return Err("late registration unexpectedly succeeded".into()),
    }

    app.run_ticks(3)?;
    app.shutdown()?;
    let count = app.world().resource::<u64>().ok_or("missing counter")?;
    assert_eq!(*count, 5);
    println!("ticks={} count={count}", app.clock().tick());
    Ok(())
}
