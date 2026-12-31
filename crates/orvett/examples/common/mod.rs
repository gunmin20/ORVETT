use orvett::prelude::*;
use std::error::Error;

pub fn show(scene: Scene) -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let smoke = match args.next().as_deref() {
        Some("--offscreen") => {
            let path = args.next().ok_or("expected output PNG path")?;
            return orvett::capture_png(&scene, 960, 540, path);
        }
        Some("--smoke") => true,
        None => false,
        _ => return Err("expected --smoke or --offscreen FILE.png".into()),
    };
    let mut app = App::default();
    if smoke {
        app.add_system(Stage::FixedUpdate, |_, ctx| {
            if ctx.clock.tick() == 30 {
                ctx.request_exit()
            }
        });
    }
    run_rendered(&mut app, WindowConfig::default(), scene)?;
    assert_eq!(app.state(), Lifecycle::Stopped);
    Ok(())
}
