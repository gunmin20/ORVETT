//! Inspect a running simulation at two explicit checkpoints.
use orvett::prelude::*;

struct Player;
struct Temporary;
struct Level;

fn report(world: &World) -> WorldStats {
    let stats = world.stats();
    println!(
        "entities={} component_types={} resources={}",
        stats.entities, stats.component_types, stats.resources
    );
    let mut columns: Vec<ComponentStats> = world.component_stats().collect();
    columns.sort_unstable_by_key(|s| s.type_name);
    for column in columns {
        println!("  {}={}", column.type_name, column.count);
    }
    stats
}

fn main() -> Result<(), EngineError> {
    let mut app = App::default();
    let world = app.world_mut();
    world.insert_resource(Level);
    let player = world.spawn();
    world.insert(player, Player).unwrap();
    let effect = world.spawn();
    world.insert(effect, Temporary).unwrap();

    app.add_system(Stage::FixedUpdate, move |world, ctx| {
        if ctx.clock.tick() == 3 {
            assert!(world.despawn(effect));
        }
    });
    app.run_ticks(2)?;
    let before = report(app.world());
    app.run_ticks(1)?;
    let after = report(app.world());
    assert_eq!(
        before,
        WorldStats {
            entities: 2,
            component_types: 2,
            resources: 1
        }
    );
    assert_eq!(
        after,
        WorldStats {
            entities: 1,
            ..before
        }
    );
    assert_eq!(app.world().component_count::<Temporary>(), Some(0));
    assert_eq!(app.world().component_count::<Player>(), Some(1));
    app.shutdown()
}
