use orvett::prelude::*;
pub type Result = std::result::Result<(), Box<dyn std::error::Error>>;

pub fn run(mut app: App, mut scene: Scene) -> Result {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("--offscreen") => {
            let path = args.next().ok_or("missing PNG path")?;
            let width = args.next().unwrap_or("960".into()).parse()?;
            let height = args.next().unwrap_or("540".into()).parse()?;
            let ticks = args.next().unwrap_or("1".into()).parse()?;
            app.world_mut()
                .insert_resource(WindowSize { width, height });
            app.run_ticks(ticks)?;
            scene.extract_view(app.world(), [width, height]);
            orvett::capture_png(&scene, width, height, path)?;
            app.shutdown()?;
            return Ok(());
        }
        Some("--smoke") => {
            app.add_system(Stage::FixedUpdate, |_, ctx| {
                if ctx.clock.tick() == 30 {
                    ctx.request_exit()
                }
            });
        }
        None => (),
        _ => return Err("expected --smoke or --offscreen path [width height ticks]".into()),
    }
    run_rendered(&mut app, WindowConfig::default(), scene)?;
    Ok(())
}
