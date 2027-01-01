use super::demo;
use orvett::prelude::*;
pub fn run(mode: &str) -> demo::Result {
    let mut app = App::default();
    let layered = mode != "tilemap_basic";
    let collision = mode == "tilemap_collision";
    let size = if mode == "tilemap_culling" { 512 } else { 24 };
    let mut map = TileMap::new(
        TilemapConfig {
            width: size,
            height: size,
            size: 40.,
            origin: (0, 0),
        },
        [
            (
                'g',
                TileProperties {
                    name: "grass".into(),
                    metadata: Default::default(),
                    collider: None,
                },
            ),
            (
                'w',
                TileProperties {
                    name: "wall".into(),
                    metadata: Default::default(),
                    collider: Some(TileCollider {
                        half: [20.; 2],
                        trigger: false,
                    }),
                },
            ),
        ]
        .into(),
        vec![
            TileLayer::new("ground".into(), 0),
            TileLayer::new("arches".into(), 1),
        ],
    )?;
    for y in 0..size as i32 {
        for x in 0..size as i32 {
            map.set(0, (x, y), Some('g'))?;
            if (x % 8 == 3 && y % 6 != 2) || (y % 6 == 0 && x % 8 < 4) {
                map.set(1, (x, y), Some('w'))?;
            }
        }
    }
    map.set_visible(1, layered)?;
    let mut camera = Camera2D::default();
    camera.position = Vec2::new(480., -300.);
    let visible = map.view(camera.position, Vec2::new(480., 270.));
    let w = app.world_mut();
    w.insert_resource(camera);
    let mut scene = Scene::clear([0.06, 0.12, 0.15]);
    let pixels = Texture::rgba(1, 1, vec![255; 4])?;
    for (layer, t) in map.visible(visible) {
        let p = map.center(t.at);
        let mut q = TexturedQuad::new(pixels.clone(), Vec2::splat(38.));
        q.transform.translation = p;
        q.tint = if layer == 1 {
            if collision {
                [0.9, 0.24, 0.09, 1.]
            } else {
                [0.9, 0.63, 0.26, 1.]
            }
        } else if (t.at.0 + t.at.1) % 2 == 0 {
            [0.08, 0.43, 0.35, 1.]
        } else {
            [0.1, 0.48, 0.38, 1.]
        };
        scene.quads.push(q);
        if collision && let Some(c) = map.collider(layer, t.at) {
            let e = w.spawn();
            w.insert(e, c)?;
        }
    }
    println!(
        "{} visible tiles from {} cells per layer",
        scene.quads.len(),
        size * size
    );
    if collision {
        let e = w.spawn();
        w.insert(
            e,
            Collider::new(
                Vec2::new(50., -140.),
                Shape::Aabb {
                    half: Vec2::splat(14.),
                },
            )
            .unwrap(),
        )?;
        let mut s = Sprite::new(pixels);
        s.size = Vec2::splat(28.);
        w.insert(e, s)?;
        w.insert(e, Transform2D::default())?;
        app.add_system(Stage::FixedUpdate, move |w, _| {
            move_kinematic(w, e, Vec2::X * 7.).unwrap();
            w.get_mut::<Transform2D>(e).unwrap().translation = w.get::<Collider>(e).unwrap().center;
        });
    }
    demo::run(app, scene)
}
