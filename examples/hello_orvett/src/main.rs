use orvett::prelude::*;

struct Position(i32);
struct Movement;

impl Plugin for Movement {
    fn build(self, app: &mut App) {
        app.add_system(Stage::Startup, |world, _| {
            world.register::<Position>();
            let player = world.spawn();
            world.insert(player, Position(0)).unwrap();
        })
        .add_system(Stage::FixedUpdate, |world, _| {
            for (_, position) in world.query_mut::<Position>() {
                position.0 += 2;
            }
        })
        .add_system(Stage::Update, |world, ctx| {
            for (_, position) in world.query::<Position>() {
                println!("frame={} x={}", ctx.clock.frame(), position.0);
            }
            if ctx.clock.frame() == 3 {
                ctx.request_exit()
            }
        })
        .add_system(Stage::Shutdown, |_, _| println!("Goodbye from Orvett!"));
    }
}

fn main() -> Result<(), EngineError> {
    let mut app = App::default();
    app.add_plugin(Movement);
    let delta = app.clock().fixed_delta();
    while app.step(delta)? == Lifecycle::Running {}
    assert_eq!(app.clock().tick(), 3);
    Ok(())
}
