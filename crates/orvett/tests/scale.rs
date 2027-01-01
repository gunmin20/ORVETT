#![cfg(feature = "render")]
use orvett::prelude::*;
use std::time::Instant;
#[test]
#[ignore = "manual CPU and adapter timing"]
fn sprite_costs() {
    let texture = Texture::rgba(4, 4, vec![255; 64]).unwrap();
    for n in [100, 1000, 10000] {
        let mut w = World::default();
        let mut scene = Scene::clear([0.; 3]);
        w.insert_resource(Camera2D::default());
        for i in 0..n {
            let e = w.spawn();
            w.insert(e, Sprite::new(texture.clone())).unwrap();
            w.insert(
                e,
                Transform2D {
                    translation: Vec2::new(
                        (i % 100) as f32 * 5. - 250.,
                        (i / 100) as f32 * 5. - 250.,
                    ),
                    ..Default::default()
                },
            )
            .unwrap();
        }
        scene.extract(&w);
        let mut samples = [0; 31];
        for v in &mut samples {
            let t = Instant::now();
            scene.extract(&w);
            *v = t.elapsed().as_nanos();
            assert_eq!(scene.textured_draws().count(), n);
        }
        samples.sort();
        let mut capture = [0; 3];
        for v in &mut capture {
            let t = Instant::now();
            let pixels = render_rgba(&scene, 960, 540).unwrap();
            *v = t.elapsed().as_micros();
            assert!(pixels.as_chunks::<4>().0.iter().any(|p| *p == [255; 4]));
        }
        capture.sort();
        println!(
            "sprites {n} extract_ns {} offscreen_us {}",
            samples[15], capture[1]
        );
    }
}
