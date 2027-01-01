use super::{controls, demo, hero};
use orvett::prelude::*;
#[derive(PartialEq, Eq, Clone, Copy)]
pub enum Mode {
    Atlas,
    Animation,
    Control,
}
pub fn run(mode: Mode) -> demo::Result {
    let sheet = hero::sheet();
    let mut app = App::default();
    let w = app.world_mut();
    w.insert_resource(Camera2D::default());
    w.insert_resource(Input::default());
    let mut actors = Vec::new();
    let count = match mode {
        Mode::Atlas => 9,
        Mode::Animation => 3,
        Mode::Control => 1,
    };
    for n in 0..count {
        let e = w.spawn();
        let mut sprite = Sprite::new(sheet.frame(n).unwrap());
        sprite.size *= if count == 9 { 6. } else { 9. };
        let pos = match mode {
            Mode::Atlas => Vec2::new((n % 3) as f32 - 1., 1. - (n / 3) as f32) * 170.,
            _ => Vec2::new((n as f32 - (count - 1) as f32 * 0.5) * 260., 0.),
        };
        w.insert(e, sprite)?;
        w.insert(
            e,
            Transform2D {
                translation: pos,
                ..Default::default()
            },
        )?;
        actors.push((e, hero::Motion::new(&sheet)));
    }
    app.add_system(Stage::FixedUpdate, move |w, c| {
        let i = w.resource::<Input>().unwrap();
        if i.just_pressed(KeyCode::Escape) {
            c.request_exit();
        }
        let dir = controls::movement(i);
        let sprint = i.pressed(KeyCode::ShiftLeft) || i.pressed(KeyCode::ShiftRight);
        let wheel = i.wheel()[1];
        controls::zoom(w.resource_mut::<Camera2D>().unwrap(), wheel as f32);
        for (n, (e, m)) in actors.iter_mut().enumerate() {
            let state = match mode {
                Mode::Atlas => continue,
                Mode::Animation => n,
                Mode::Control => {
                    let p = &mut w.get_mut::<Transform2D>(*e).unwrap().translation;
                    *p = (*p + dir * if sprint { 5. } else { 2. })
                        .clamp(Vec2::new(-380., -155.), Vec2::new(380., 155.));
                    if dir == Vec2::ZERO {
                        0
                    } else if sprint {
                        2
                    } else {
                        1
                    }
                }
            };
            m.update(w.get_mut::<Sprite>(*e).unwrap(), state, dir.x);
        }
    });
    demo::run(app, Scene::clear([0.056, 0.13, 0.19]))
}
