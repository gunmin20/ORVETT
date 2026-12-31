//! Run interactively or use --smoke to exit after three fixed ticks.
use orvett::prelude::*;

fn main() -> Result<(), WindowError> {
    let smoke = std::env::args().any(|arg| arg == "--smoke");
    let mut app = App::default();
    let mut last_size = None;
    app.add_system(Stage::Startup, |world, _| {
        let size = world.resource::<WindowSize>().unwrap();
        println!("opened {}x{}", size.width, size.height);
    })
    .add_system(Stage::Update, move |world, _| {
        let size = *world.resource::<WindowSize>().unwrap();
        if last_size != Some(size) {
            println!("size {}x{}", size.width, size.height);
            last_size = Some(size);
        }
    })
    .add_system(Stage::FixedUpdate, move |_, ctx| {
        if smoke && ctx.clock.tick() == 3 {
            ctx.request_exit();
        }
    })
    .add_system(Stage::Shutdown, |_, ctx| {
        println!("closed ticks={}", ctx.clock.tick());
    });
    let stopped = run_window(app, WindowConfig::default())?;
    assert_eq!(stopped.state(), Lifecycle::Stopped);
    if smoke {
        assert_eq!(stopped.clock().tick(), 3);
    }
    Ok(())
}
