//! A courier at the river crossing. WASD or arrows move, wheel zooms, R resets and Escape exits.
#[path = "playground/art.rs"]
mod art;
mod controls;
mod demo;
use orvett::prelude::*;

fn place(w: &mut World, image: &Texture, x: i32, y: i32, order: i32) -> Entity {
    let mut sprite = Sprite::new(image.clone());
    sprite.size *= 3.;
    sprite.order = order;
    let e = w.spawn();
    w.insert(e, sprite).unwrap();
    w.insert(
        e,
        Transform2D {
            translation: Vec2::new(x as f32 * 3., -3. * y as f32),
            ..Default::default()
        },
    )
    .unwrap();
    e
}
fn setup() -> (App, Scene, Entity) {
    let mut app = App::default();
    let w = app.world_mut();
    w.insert_resource(Input::default());
    w.insert_resource(Camera2D::default());
    place(w, &art::ground(), 0, 0, -20);
    let pine = art::pine();
    for (x, y) in art::forest() {
        let e = place(w, &pine, x, y, 0);
        let tree = w.get_mut::<Sprite>(e).unwrap();
        tree.flip_x = x % 2 == 0;
        if y % 3 == 0 {
            tree.tint = [0.65, 0.83, 1., 1.];
        }
    }
    let flowers = art::flower();
    for i in -14i32..15 {
        for j in -5i32..6 {
            let x = i * 34 + (j * 13).rem_euclid(23);
            let y = j * 43 + (i * 7).rem_euclid(19) - 8;
            if y.abs() < 21 || (-124..-40).contains(&x) {
                continue;
            }
            let a = place(w, &flowers, x, y, -10);
            if (i + j) % 2 == 0 {
                w.get_mut::<Sprite>(a).unwrap().tint = [1., 0.22, 0.28, 1.];
            }
            if i % 2 == 0 {
                place(w, &flowers, x + 6, y + 4, -10);
            }
        }
    }
    let mushroom = art::mushroom();
    for (x, y) in [
        (-142, -29),
        (-131, 38),
        (-44, 54),
        (-34, 50),
        (65, 44),
        (77, 47),
        (131, -31),
        (-31, -48),
    ] {
        place(w, &mushroom, x, y, 1);
    }
    let gem = art::gem();
    for (x, y) in [
        (-174, 0),
        (-120, 0),
        (-82, 0),
        (-44, 0),
        (42, 6),
        (77, 0),
        (112, -6),
        (147, 0),
        (182, 7),
    ] {
        place(w, &gem, x, y, 2);
    }
    place(w, &art::sign(), 34, -23, 3);
    let player = place(w, &art::courier(), 0, 0, 10);
    // Use a texel boundary as pivot so odd-sized sprites align at integral zoom.
    let courier = w.get_mut::<Sprite>(player).unwrap();
    let pixels = courier.size / 3.;
    courier.anchor = (pixels * 0.5).floor() / pixels;
    app.add_system(Stage::FixedUpdate, move |w, c| {
        let i = w.resource::<Input>().unwrap();
        if i.just_pressed(KeyCode::Escape) {
            c.request_exit();
            return;
        }
        let reset = i.just_pressed(KeyCode::KeyR);
        let delta = controls::movement(i) * c.clock.fixed_delta().as_secs_f32() * 180.;
        let scroll = i.wheel()[1] as f32;
        let pose = w.get_mut::<Transform2D>(player).unwrap();
        let bounds = Vec2::new(580., 390.);
        pose.translation = if reset {
            Vec2::ZERO
        } else {
            (pose.translation + delta).clamp(-bounds, bounds)
        };
        let position = pose.translation;
        if reset || delta.x != 0. {
            w.get_mut::<Sprite>(player).unwrap().flip_x = !reset && delta.x < 0.;
        }
        let camera = w.resource_mut::<Camera2D>().unwrap();
        if reset {
            *camera = Camera2D::default();
        } else {
            controls::zoom(camera, scroll);
            camera.position = position.round();
        }
    });
    (app, Scene::clear([0.03, 0.18, 0.12]), player)
}
fn main() -> demo::Result {
    let (app, scene, _) = setup();
    demo::run(app, scene)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn diagonal_speed_flip_zoom_reset_and_quit() {
        let (mut app, _, player) = setup();
        let i = app.world_mut().resource_mut::<Input>().unwrap();
        i.press(KeyCode::KeyA);
        i.press(KeyCode::KeyW);
        i.scroll([0., 1.]);
        app.run_ticks(10).unwrap();
        let pose = app.world().get::<Transform2D>(player).unwrap();
        assert!((pose.translation.length() - 30.).abs() < 0.001);
        assert!(app.world().get::<Sprite>(player).unwrap().flip_x);
        let camera = app.world().resource::<Camera2D>().unwrap();
        assert_eq!(camera.position, pose.translation.round());
        assert_eq!(camera.zoom(), 1.15);
        let i = app.world_mut().resource_mut::<Input>().unwrap();
        i.reset();
        i.press(KeyCode::KeyR);
        app.run_ticks(1).unwrap();
        assert_eq!(
            app.world().resource::<Camera2D>(),
            Some(&Camera2D::default())
        );
        assert!(!app.world().get::<Sprite>(player).unwrap().flip_x);
        app.world_mut()
            .resource_mut::<Input>()
            .unwrap()
            .press(KeyCode::Escape);
        assert_eq!(app.run_ticks(1).unwrap(), Lifecycle::Stopped);
    }
    #[test]
    #[ignore = "requires an adapter"]
    fn movement_changes_rendered_pixels() {
        let (mut app, mut scene, _) = setup();
        app.run_ticks(1).unwrap();
        scene.extract(app.world());
        let before = render_rgba(&scene, 960, 540).unwrap();
        app.world_mut()
            .resource_mut::<Input>()
            .unwrap()
            .press(KeyCode::KeyD);
        app.run_ticks(20).unwrap();
        scene.extract(app.world());
        let after = render_rgba(&scene, 960, 540).unwrap();
        let changed = before
            .as_chunks::<4>()
            .0
            .iter()
            .zip(after.as_chunks::<4>().0.iter())
            .filter(|(a, b)| a != b)
            .count();
        eprintln!("changed pixels {changed}");
        assert!(changed > 10000);
    }
    #[test]
    #[ignore = "requires an adapter"]
    fn courier_outline_is_pixel_aligned() {
        let (mut app, mut scene, _) = setup();
        app.run_ticks(1).unwrap();
        scene.extract(app.world());
        for (w, h) in [(960, 540), (1920, 1080), (3440, 1440)] {
            let image = render_rgba(&scene, w, h).unwrap();
            let mut lo = (w, h);
            let mut hi = (0, 0);
            let radius = h / 10;
            for y in h / 2 - radius..h / 2 + radius {
                for x in w / 2 - radius..w / 2 + radius {
                    let index = ((y * w + x) * 4) as usize;
                    if image[index..index + 3] == [22, 39, 67] {
                        lo = (lo.0.min(x), lo.1.min(y));
                        hi = (hi.0.max(x + 1), hi.1.max(y + 1));
                    }
                }
            }
            // The outline spans 19 by 25 texels, each three units across.
            let pixel = h / 180;
            assert_eq!((hi.0 - lo.0, hi.1 - lo.1), (19 * pixel, 25 * pixel));
        }
    }
}
