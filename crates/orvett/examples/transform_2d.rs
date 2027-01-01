mod demo;
use orvett::prelude::*;
fn main() -> demo::Result {
    let mut app = App::default();
    app.world_mut().insert_resource(Camera2D::default());
    let mut scene = Scene::clear([0.006, 0.012, 0.035]);
    for i in -3..=3 {
        let e = app.world_mut().spawn();
        let x = i as f32;
        app.world_mut()
            .insert(
                e,
                Transform2D {
                    translation: Vec2::new(x * 126., x.sin() * 70.),
                    rotation: x * 0.32,
                    scale: Vec2::splat(120. - x.abs() * 14.),
                },
            )
            .unwrap();
        let mut mesh = Scene::triangle().meshes.remove(0);
        mesh.entity = Some(e);
        scene.meshes.push(mesh);
    }
    app.add_system(Stage::FixedUpdate, |world, ctx| {
        for (_, t) in world.query_mut::<Transform2D>() {
            t.rotation += ctx.clock.fixed_delta().as_secs_f32();
        }
    });
    demo::run(app, scene)
}
