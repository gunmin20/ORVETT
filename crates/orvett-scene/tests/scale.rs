//! Release-only measurements. No adapter required.
use orvett_assets::*;
use orvett_collision::*;
use orvett_ecs::World;
use orvett_render::{Camera2D, Scene, Sprite, Texture, Transform2D};
use orvett_scene::{SceneLoader, SceneManager, SceneSerializer};
use orvett_tilemap::*;
use std::{hint::black_box, time::Instant};
fn report(name: &str, n: usize, mut samples: Vec<u128>) {
    samples.sort_unstable();
    println!(
        "bench,{name},{n},{},{},{},{}",
        samples.len(),
        samples[0],
        samples[samples.len() / 2],
        samples[samples.len() - 1]
    );
}
fn measure(name: &str, n: usize, mut f: impl FnMut()) {
    f();
    report(
        name,
        n,
        (0..11)
            .map(|_| {
                let start = Instant::now();
                f();
                start.elapsed().as_nanos()
            })
            .collect(),
    );
}
fn rss() -> Option<u64> {
    std::fs::read_to_string("/proc/self/status")
        .ok()?
        .lines()
        .find(|s| s.starts_with("VmRSS:"))?
        .split_whitespace()
        .nth(1)?
        .parse()
        .ok()
}
#[test]
#[ignore = "explicit release benchmark"]
fn scale() {
    for n in [1000, 10000, 100000] {
        let mut spawn = vec![];
        let mut despawn = vec![];
        for _ in 0..11 {
            let mut w = World::default();
            let mut entities = Vec::with_capacity(n);
            let start = Instant::now();
            for _ in 0..n {
                entities.push(w.spawn())
            }
            spawn.push(start.elapsed().as_nanos());
            for &e in &entities {
                w.insert(e, 1u32).unwrap();
            }
            if spawn.len() == 1 {
                measure("lookup", n, || {
                    let sum: u32 = entities.iter().map(|&e| *w.get::<u32>(e).unwrap()).sum();
                    assert_eq!(sum, n as u32)
                });
                measure("query", n, || {
                    assert_eq!(w.query::<u32>().map(|(_, i)| *i).sum::<u32>(), n as u32)
                });
            }
            let start = Instant::now();
            for e in entities {
                assert!(w.despawn(e))
            }
            despawn.push(start.elapsed().as_nanos());
        }
        report("spawn", n, spawn);
        report("despawn", n, despawn);
    }
    for n in [100, 1000, 10000] {
        let mut w = World::default();
        let tex = Texture::rgba(1, 1, vec![255; 4]).unwrap();
        w.insert_resource(Camera2D::default());
        for i in 0..n {
            let e = w.spawn();
            w.insert(e, Sprite::new(tex.clone())).unwrap();
            w.insert(
                e,
                Transform2D {
                    translation: Vec2::new((i % 100) as f32 * 30., (i / 100) as f32 * 30.),
                    ..Default::default()
                },
            )
            .unwrap();
        }
        let mut scene = Scene::clear([0.; 3]);
        measure("sprites_full", n, || {
            scene.extract(&w);
            assert_eq!(scene.textured_draws().count(), n)
        });
        measure("sprites_view", n, || {
            scene.extract_view(&w, [960, 540]);
            black_box(scene.textured_draws().count());
        });
        println!("render {n} {:?}", scene.stats());
        for (layout, spacing, fixed) in [
            ("sparse", 4., false),
            ("dense", 1.5, false),
            ("static", 1.5, true),
        ] {
            let mut w = World::default();
            let mut contacts = Contacts::default();
            for i in 0..n {
                let e = w.spawn();
                let mut c = Collider::new(
                    Vec2::new((i % 100) as f32, (i / 100) as f32) * spacing,
                    Shape::Circle { radius: 1. },
                )
                .unwrap();
                c.fixed = fixed;
                w.insert(e, c).unwrap();
            }
            measure(layout, n, || {
                let count = contacts.update(&w).len();
                if layout == "dense" {
                    assert!(count > 0)
                } else {
                    assert_eq!(count, 0)
                }
            });
            println!("candidates {layout} {n} {}", contacts.candidates());
        }
    }
    for n in [32, 128, 256, 512] {
        let mut m = TileMap::new(
            TilemapConfig {
                width: n,
                height: n,
                size: 32.,
                origin: (0, 0),
            },
            [(
                'X',
                TileProperties {
                    name: "wall".into(),
                    metadata: Default::default(),
                    collider: None,
                },
            )]
            .into(),
            vec![TileLayer::new("terrain".into(), 0)],
        )
        .unwrap();
        for y in 0..n as i32 {
            for x in 0..n as i32 {
                m.set(0, (x, y), Some('X')).unwrap();
            }
        }
        let area = m.view(Vec2::new(480., -270.), Vec2::new(480., 270.));
        for (name, b) in [("tiles_full", m.bounds()), ("tiles_view", area)] {
            measure(name, n as usize, || {
                let sum = m.visible(b).map(|(_, t)| t.id as usize).sum::<usize>();
                black_box(sum);
            });
        }
    }
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../orvett/assets");
    let mut a = AssetServer::new(root).unwrap();
    let file = "meadow.json";
    measure("cold", 1, || {
        let mut server = AssetServer::new(root).unwrap();
        black_box(server.load::<TileMap>(file).unwrap());
    });
    let h = a.load::<TileMap>(file).unwrap();
    measure("cached", 1, || {
        black_box(a.load::<TileMap>(file).unwrap());
    });
    measure("reload", 1, || a.reload(&h).unwrap());
    let mut unload = vec![];
    for _ in 0..11 {
        let handle = a.load::<TileMap>(file).unwrap();
        let start = Instant::now();
        assert!(a.unload(&handle));
        unload.push(start.elapsed().as_nanos());
    }
    report("unload", 1, unload);
    let data = include_bytes!("../../orvett/assets/gallery.scene.json");
    let s = SceneLoader::parse(data).unwrap();
    let mut m = SceneManager::default();
    let mut w = World::default();
    measure("scene_load", 1, || {
        black_box(SceneLoader::parse(data).unwrap());
    });
    measure("scene_save", 1, || {
        black_box(SceneSerializer::encode(&s).unwrap());
    });
    measure("scene_reload", 1, || {
        m.switch(&mut w, &mut a, SceneLoader::parse(data).unwrap())
            .unwrap()
    });
    measure("scene_switch", 100, || {
        for _ in 0..100 {
            m.switch(&mut w, &mut a, s.clone()).unwrap();
        }
    });
    m.unload(&mut w);
    a.collect();
    assert_eq!(a.stats().count, 0);
    let before = rss();
    for _ in 0..500 {
        m.switch(&mut w, &mut a, s.clone()).unwrap();
        m.unload(&mut w);
        a.collect();
        assert_eq!(a.stats().count, 0);
    }
    println!("RSS_KiB {before:?} {:?}, cached {}", rss(), a.stats().count);
}
