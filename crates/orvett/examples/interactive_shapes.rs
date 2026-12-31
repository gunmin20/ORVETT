mod controls;
mod demo;
use orvett::prelude::*;
fn main() -> demo::Result {
    let mut app = App::default();
    let mut scene = Scene::triangle();
    let e = app.world_mut().spawn();
    app.world_mut().insert_resource(Input::default());
    app.world_mut().insert_resource(Camera2D::default());
    app.world_mut()
        .insert(
            e,
            Transform2D {
                scale: Vec2::splat(140.),
                ..Default::default()
            },
        )
        .unwrap();
    scene.meshes[0].entity = Some(e);
    for x in [-240., 240.] {
        let mut m = Scene::triangle().meshes.remove(0);
        m.transform = Transform2D {
            translation: Vec2::new(x, 0.),
            scale: Vec2::splat(70.),
            rotation: x.signum(),
        };
        scene.meshes.push(m);
    }
    app.add_system(Stage::FixedUpdate, move |w, c| {
        let i = w.resource::<Input>().unwrap();
        if i.just_pressed(KeyCode::Escape) {
            c.request_exit();
        }
        let delta = controls::movement(i) * 200. * c.clock.fixed_delta().as_secs_f32();
        let lines = i.wheel()[1] as f32;
        w.get_mut::<Transform2D>(e).unwrap().translation += delta;
        controls::zoom(w.resource_mut::<Camera2D>().unwrap(), lines);
    });
    demo::run(app, scene)
}
