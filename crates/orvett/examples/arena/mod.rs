use super::{controls, demo};
use orvett::prelude::*;

fn body(w: &mut World, center: Vec2, half: Vec2, round: bool, trigger: bool) -> Entity {
    let shape = if round {
        Shape::Circle { radius: half.x }
    } else {
        Shape::Aabb { half }
    };
    let mut c = Collider::new(center, shape).unwrap();
    c.fixed = true;
    c.trigger = trigger;
    let mut data = Vec::new();
    for y in 0..64 {
        for x in 0..64 {
            let d = Vec2::new(x as f32 - 31.5, y as f32 - 31.5);
            let r = if round {
                d.length()
            } else {
                d.abs().max_element()
            };
            let shade = if r > 29. { 200 } else { 255 };
            data.extend([shade, shade, shade, if r > 32. { 0 } else { 255 }]);
        }
    }
    let mut s = Sprite::new(Texture::rgba(64, 64, data).unwrap());
    s.size = half * 2.;
    s.tint = if trigger {
        [0.1, 0.9, 0.55, 0.55]
    } else {
        [0.24, 0.42, 0.75, 1.]
    };
    let e = w.spawn();
    w.insert(e, c).unwrap();
    w.insert(e, s).unwrap();
    w.insert(
        e,
        Transform2D {
            translation: center,
            ..Default::default()
        },
    )
    .unwrap();
    e
}
pub fn run(sensors: bool, arena: bool) -> demo::Result {
    let mut app = App::default();
    let w = app.world_mut();
    w.insert_resource(Input::default());
    w.insert_resource(Camera2D::default());
    let player = body(w, Vec2::new(-300., 0.), Vec2::splat(22.), true, false);
    w.get_mut::<Collider>(player).unwrap().fixed = false;
    let s = w.get_mut::<Sprite>(player).unwrap();
    s.tint = [1., 0.42, 0.09, 1.];
    s.order = 2;
    body(
        w,
        Vec2::ZERO,
        Vec2::new(36., 114.),
        false,
        sensors && !arena,
    );
    if arena {
        for sign in [-1., 1.] {
            body(
                w,
                Vec2::new(sign * 460., 0.),
                Vec2::new(12., 250.),
                false,
                false,
            );
            body(
                w,
                Vec2::new(0., sign * 238.),
                Vec2::new(460., 12.),
                false,
                false,
            );
            body(
                w,
                Vec2::new(sign * 210., sign * 110.),
                Vec2::splat(69.),
                true,
                false,
            );
            body(
                w,
                Vec2::new(sign * 180., -sign * 86.),
                Vec2::splat(55.),
                true,
                true,
            );
        }
    }
    let mut contacts = Contacts::default();
    app.add_system(Stage::FixedUpdate, move |w, c| {
        let input = w.resource::<Input>().unwrap();
        if input.just_pressed(KeyCode::Escape) {
            c.request_exit();
        }
        let velocity = controls::movement(input) * 4.;
        let wheel = input.wheel()[1];
        controls::zoom(w.resource_mut::<Camera2D>().unwrap(), wheel as f32);
        move_kinematic(w, player, velocity).unwrap();
        w.get_mut::<Transform2D>(player).unwrap().translation =
            w.get::<Collider>(player).unwrap().center;
        for event in contacts.update(w) {
            let other = if event.pair.0 == player {
                event.pair.1
            } else {
                event.pair.0
            };
            if w.get::<Collider>(other).unwrap().trigger {
                w.get_mut::<Sprite>(other).unwrap().tint = if event.phase == Phase::Exit {
                    [0.1, 0.9, 0.55, 0.55]
                } else {
                    [1., 0.9, 0.1, 1.]
                };
            }
        }
    });
    demo::run(app, Scene::clear([0.025, 0.05, 0.11]))
}
