//! Orvett Meadow. All rules and art belong to this example.
#[path = "meadow/art.rs"]
mod art;
mod controls;
mod hero;
#[path = "meadow/map.rs"]
mod map;
#[path = "meadow/replay.rs"]
mod replay;
#[cfg(feature = "audio")]
#[path = "meadow/sound.rs"]
mod sound;
#[cfg(feature = "audio")]
mod sounds;
#[path = "meadow/ui.rs"]
mod ui;
use map::*;
use orvett::prelude::*;

#[derive(Debug, PartialEq, Clone, Copy)]
struct State {
    position: Vec2,
    blocked: bool,
    found: u16,
    paused: bool,
    won: bool,
    ticks: u64,
}
impl Default for State {
    fn default() -> Self {
        Self {
            position: point((16, 13)),
            blocked: false,
            found: 0,
            paused: false,
            won: false,
            ticks: 0,
        }
    }
}
impl State {
    fn count(self) -> usize {
        self.found.count_ones() as usize
    }
}
fn setup(size: WindowSize) -> (App, Scene) {
    let mut app = App::default();
    let w = app.world_mut();
    let mut assets = AssetServer::new(concat!(env!("CARGO_MANIFEST_DIR"), "/assets")).unwrap();
    let scene = assets.load::<WorldScene>("meadow.scene.json").unwrap();
    let descriptor = assets.get(&scene).unwrap().clone();
    SceneManager::default()
        .switch(w, &mut assets, descriptor)
        .unwrap();
    let handle = w.query::<AssetHandle<TileMap>>().next().unwrap().1;
    let map = assets.get(handle).unwrap().clone();
    w.insert_resource(assets);
    w.insert_resource(size);
    w.insert_resource(Input::default());
    w.insert_resource(State::default());
    assert_eq!(
        (map.config().width, map.config().height, map.config().size),
        (WIDTH as u32, HEIGHT as u32, TILE)
    );
    let o = map.objects();
    let places = Places {
        start: o["start"],
        exit: o["exit"],
        gems: std::array::from_fn(|i| o[&format!("gem{i:02}")]),
    };
    let mut level = Level::build(w, &map, places);
    w.insert_resource(places);
    w.insert_resource(map);
    let hud = ui::Hud::new(w);
    let initial = State {
        position: point(places.start),
        ..State::default()
    };
    let mut state = initial;
    #[cfg(feature = "audio")]
    w.insert_resource(sound::Effects::new());
    app.add_system(Stage::FixedUpdate, move |w, c| {
        let i = w.resource::<Input>().unwrap();
        if i.just_pressed(KeyCode::Escape) {
            c.request_exit();
            return;
        }
        let reset = i.just_pressed(KeyCode::KeyR);
        let direction = controls::movement(i);
        let sprint = i.pressed(KeyCode::ShiftLeft) || i.pressed(KeyCode::ShiftRight);
        let wheel = i.wheel()[1];
        if reset {
            state = initial;
            level.restart(w);
            *w.resource_mut::<Camera2D>().unwrap() = Camera2D::default();
        } else if i.just_pressed(KeyCode::KeyP) && !state.won {
            state.paused = !state.paused;
        } else if !state.paused && !state.won {
            state.ticks += 1;
            let mv =
                move_kinematic(w, level.player, direction * if sprint { 6. } else { 3. }).unwrap();
            state.blocked = mv.blocked;
            let pos = w.get::<Collider>(level.player).unwrap().center;
            let travel = pos - state.position;
            state.position = pos;
            for e in mv.triggers {
                if let Some(&Gem(n)) = w.get::<Gem>(e) {
                    let bit = 1 << n;
                    if state.found & bit == 0 {
                        state.found |= bit;
                        w.get_mut::<Sprite>(e).unwrap().visible = false;
                    }
                }
            }
            state.won = state.count() == COUNT
                && w.get::<Collider>(level.player)
                    .unwrap()
                    .contact(*w.get::<Collider>(level.exit).unwrap())
                    .is_some();
            level.animate(w, state, travel, sprint);
            controls::zoom(w.resource_mut::<Camera2D>().unwrap(), wheel as f32);
        }
        let size = *w.resource::<WindowSize>().unwrap();
        let camera = w.resource_mut::<Camera2D>().unwrap();
        let aspect = size.width.max(1) as f32 / size.height.max(1) as f32;
        let min_zoom = (540. * aspect / (WIDTH as f32 * TILE))
            .max(540. / (HEIGHT as f32 * TILE))
            .max(0.75);
        camera.set_zoom(camera.zoom().max(min_zoom)).unwrap();
        let half = Vec2::new(aspect, 1.) * 270. / camera.zoom();
        let map_half = Vec2::new(WIDTH as f32, HEIGHT as f32) * TILE * 0.5;
        let center = map_half * Vec2::new(1., -1.);
        let limit = (map_half - half).max(Vec2::ZERO);
        camera.position = (state.position - center).clamp(-limit, limit).round() + center;
        hud.place(w, state, aspect);
        *w.resource_mut::<State>().unwrap() = state;
        #[cfg(feature = "audio")]
        w.resource_mut::<sound::Effects>()
            .unwrap()
            .advance(state, reset);
    });
    (app, Scene::clear([0.05, 0.17, 0.16]))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let mode = args.next();
    let path = args.next();
    let width = args.next().unwrap_or("960".into()).parse()?;
    let height = args.next().unwrap_or("540".into()).parse()?;
    let ticks = args.next().unwrap_or("1".into()).parse()?;
    let (mut app, mut scene) = setup(WindowSize { width, height });
    #[cfg(feature = "audio")]
    if mode.is_none() {
        app.world_mut()
            .resource_mut::<sound::Effects>()
            .unwrap()
            .connect();
    }
    match mode.as_deref() {
        Some("--scripted") => {
            replay::play(&mut app, &mut scene, path.as_deref())?;
            app.shutdown()?;
        }
        Some("--offscreen") => {
            app.run_ticks(ticks)?;
            scene.extract_view(app.world(), [width, height]);
            orvett::capture_png(&scene, width, height, path.ok_or("missing PNG path")?)?;
            app.shutdown()?;
        }
        None | Some("--smoke") => {
            if mode.is_some() {
                app.add_system(Stage::FixedUpdate, |_, c| {
                    if c.clock.tick() == 30 {
                        c.request_exit()
                    }
                });
            }
            run_rendered(
                &mut app,
                WindowConfig {
                    title: "Orvett Meadow".into(),
                    ..Default::default()
                },
                scene,
            )?;
        }
        _ => {
            return Err(
                "use --smoke, --offscreen FILE [W H TICKS] or --scripted [DIRECTORY]".into(),
            );
        }
    }
    Ok(())
}
