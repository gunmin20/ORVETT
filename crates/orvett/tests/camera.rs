#![cfg(feature = "render")]
use orvett::prelude::*;

fn moving_square() -> (App, Scene) {
    let mut app = App::default();
    let e = app.world_mut().spawn();
    let mut camera = Camera2D::default();
    camera.position = Vec2::new(20., -10.);
    camera.set_zoom(1.5).unwrap();
    app.world_mut().insert_resource(camera);
    app.world_mut().insert(e, Transform2D::default()).unwrap();
    app.add_system(Stage::FixedUpdate, move |world, _| {
        world.get_mut::<Transform2D>(e).unwrap().translation += Vec2::new(10., 2.);
    });
    let mut scene = Scene::clear([0.; 3]);
    let mut mesh = Mesh::new(
        [[-30., 30.], [30., 30.], [30., -30.], [-30., -30.]]
            .map(|p| Vertex::new(p, [1.; 3]))
            .to_vec(),
        vec![0, 1, 2, 0, 2, 3],
    )
    .unwrap();
    mesh.entity = Some(e);
    scene.meshes.push(mesh);
    (app, scene)
}
#[test]
fn fixed_ticks_move_extracted_mesh() {
    let (mut app, mut scene) = moving_square();
    app.run_ticks(8).unwrap();
    scene.extract(app.world());
    assert_eq!(scene.meshes[0].transform.translation, Vec2::new(80., 16.));
    assert_eq!(app.clock().tick(), 8);
}
#[test]
#[ignore = "requires Vulkan, Metal or DX12"]
fn projected_bounds() {
    let (mut app, mut scene) = moving_square();
    app.run_ticks(8).unwrap();
    scene.extract(app.world());
    for [w, h] in [[960, 540], [640, 480], [1024, 1024], [3440, 1440]] {
        let image = render_rgba(&scene, w, h).unwrap();
        let mut lo = Vec2::new(w as f32, h as f32);
        let mut hi = Vec2::ZERO;
        for (i, p) in image
            .as_chunks::<4>()
            .0
            .iter()
            .enumerate()
            .filter(|(_, p)| p[0] == 255)
        {
            assert_eq!(*p, [255; 4]);
            let pos = Vec2::new((i as u32 % w) as f32, (i as u32 / w) as f32);
            lo = lo.min(pos);
            hi = hi.max(pos + Vec2::ONE);
        }
        let expected =
            Vec2::new(w as f32, h as f32) * 0.5 + Vec2::new(60., -26.) * (h as f32 / 360.);
        eprintln!("{w}x{h} bounds {lo}..{hi}");
        assert!(((hi + lo) * 0.5).abs_diff_eq(expected, 0.51));
        assert!((hi - lo).abs_diff_eq(Vec2::splat(h as f32 / 6.), 1.));
    }
}

#[test]
#[ignore = "requires an adapter"]
fn flipped_sprite_tint_and_order() {
    let mut world = World::default();
    let mut scene = Scene::clear([0.; 3]);
    let tex = Texture::rgba(
        2,
        2,
        vec![
            255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255,
        ],
    )
    .unwrap();
    let e = world.spawn();
    let mut s = Sprite::new(tex.clone());
    s.flip_x = true;
    s.flip_y = true;
    s.tint = [1., 0., 1., 1.];
    s.order = 2;
    world.insert(e, s).unwrap();
    world.insert(e, Transform2D::default()).unwrap();
    let back = world.spawn();
    world.insert(back, Sprite::new(tex)).unwrap();
    world.insert(back, Transform2D::default()).unwrap();
    scene.extract(&world);
    assert_eq!(
        render_rgba(&scene, 2, 2).unwrap(),
        [
            255, 0, 255, 255, 0, 0, 255, 255, 0, 0, 0, 255, 255, 0, 0, 255
        ]
    );
}

#[test]
#[ignore = "requires an adapter"]
fn atlas_non_square_anchor_flip_and_no_linear_bleed() {
    let mut w = World::default();
    let e = w.spawn();
    let image = Texture::rgba(
        4,
        1,
        vec![
            0, 255, 0, 255, 255, 0, 0, 255, 0, 0, 255, 255, 0, 255, 0, 255,
        ],
    )
    .unwrap()
    .with_filter(Filter::Linear);
    let mut s = Sprite::new(
        image
            .region(AtlasRegion {
                origin: [1, 0],
                size: [2, 1],
            })
            .unwrap(),
    );
    s.anchor = Vec2::ZERO;
    s.flip_x = true;
    w.insert(e, s).unwrap();
    w.insert(
        e,
        Transform2D {
            translation: Vec2::new(-1., 1.),
            ..Default::default()
        },
    )
    .unwrap();
    let mut scene = Scene::clear([0.; 3]);
    scene.extract(&w);
    let pixels = render_rgba(&scene, 8, 2).unwrap();
    assert_eq!(&pixels[..4], &[0, 0, 255, 255]);
    assert_eq!(&pixels[28..32], &[255, 0, 0, 255]);
    assert!(
        pixels[32..]
            .as_chunks::<4>()
            .0
            .iter()
            .all(|p| p[..3] == [0; 3])
    );
}

#[test]
#[ignore = "requires an adapter"]
fn culling_preserves_rotated_edge_pixels() {
    let mut world = World::default();
    world.insert_resource(Camera2D::default());
    let mut scene = Scene::clear([0.; 3]);
    let tex = Texture::rgba(1, 1, vec![255; 4]).unwrap();
    for x in [0., 999., 275.] {
        let e = world.spawn();
        let mut s = Sprite::new(if x == 999. {
            Texture::rgba(1, 1, vec![0; 4]).unwrap()
        } else {
            tex.clone()
        });
        s.size = Vec2::splat(36.);
        s.anchor = Vec2::ZERO;
        world.insert(e, s).unwrap();
        world
            .insert(
                e,
                Transform2D {
                    translation: Vec2::new(x, 0.),
                    scale: Vec2::new(-1., 1.),
                    rotation: 0.4,
                },
            )
            .unwrap();
    }
    scene.extract(&world);
    assert_eq!(scene.stats().draw_calls, 3);
    let pixels = render_rgba(&scene, 360, 360).unwrap();
    scene.extract_view(&world, [360, 360]);
    let st = scene.stats();
    assert_eq!(
        (
            st.visible_sprites,
            st.culled_sprites,
            st.draw_calls,
            st.textures
        ),
        (2, 1, 1, 1)
    );
    assert!(
        pixels
            .as_chunks::<4>()
            .0
            .iter()
            .enumerate()
            .any(|(i, p)| i % 360 > 340 && p[0] > 0)
    );
    assert_eq!(render_rgba(&scene, 360, 360).unwrap(), pixels);
}
