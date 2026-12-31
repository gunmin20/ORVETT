use orvett::prelude::*;
struct Distance(i64);
struct Speed(i64);

fn main() -> Result<(), EngineError> {
    let mut app = App::new(EngineConfig::new(50, 4)?);
    let world = app.world_mut();
    let runner = world.spawn();
    world.insert(runner, Distance(0)).unwrap();
    world.insert_resource(Speed(3));
    app.add_system(Stage::FixedUpdate, |world, _| {
        let speed = world.resource::<Speed>().unwrap().0;
        for (_, distance) in world.query_mut::<Distance>() {
            distance.0 += speed;
        }
    });
    app.run_ticks(500)?;
    app.shutdown()?;
    let distance = app.world().get::<Distance>(runner).unwrap().0;
    assert_eq!(app.clock().tick(), 500);
    assert_eq!(distance, 1500);
    println!("ticks={} distance={distance}", app.clock().tick());
    Ok(())
}
