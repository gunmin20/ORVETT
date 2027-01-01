mod demo;
use orvett::prelude::*;
fn main() -> demo::Result {
    let mut app = App::default();
    let mut camera = Camera2D::default();
    camera.set_zoom(1.25)?;
    app.world_mut().insert_resource(camera);
    let mut scene = Scene::clear([0.005, 0.01, 0.03]);
    for i in -4..=4 {
        let mut mesh = Scene::triangle().meshes.remove(0);
        mesh.transform.translation = Vec2::new(i as f32 * 170., 0.);
        mesh.transform.scale = Vec2::splat(150.);
        scene.meshes.push(mesh);
    }
    app.add_system(Stage::FixedUpdate, |world, ctx| {
        let t = ctx.clock.tick() as f32 * ctx.clock.fixed_delta().as_secs_f32();
        world.resource_mut::<Camera2D>().unwrap().position.x = t.sin() * 200.;
    });
    demo::run(app, scene)
}
