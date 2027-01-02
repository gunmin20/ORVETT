use super::*;
use std::collections::{HashMap, VecDeque};

fn route(map: &TileMap, start: Cell, end: Cell) -> Result<Vec<KeyCode>, &'static str> {
    use KeyCode::*;
    let mut queue = VecDeque::from([start]);
    let mut prev = HashMap::from([(start, (start, Space))]);
    while let Some((x, y)) = queue.pop_front() {
        if (x, y) == end {
            break;
        }
        for (next, key) in [
            ((x + 1, y), KeyD),
            ((x - 1, y), KeyA),
            ((x, y - 1), KeyW),
            ((x, y + 1), KeyS),
        ] {
            if map.coordinates(map.center(next)).is_some()
                && map.collider(0, next).is_none()
                && !prev.contains_key(&next)
            {
                prev.insert(next, ((x, y), key));
                queue.push_back(next);
            }
        }
    }
    let mut keys = Vec::new();
    let mut at = end;
    while at != start {
        let (from, key) = *prev.get(&at).ok_or("unreachable Meadow goal")?;
        keys.push(key);
        at = from;
    }
    keys.reverse();
    Ok(keys)
}
fn state(app: &App) -> State {
    *app.world().resource::<State>().unwrap()
}
pub fn play(
    app: &mut App,
    scene: &mut Scene,
    dir: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    let capture =
        |app: &App, scene: &mut Scene, name: &str| -> Result<(), Box<dyn std::error::Error>> {
            if let Some(d) = dir {
                std::fs::create_dir_all(d)?;
                scene.extract_view(app.world(), [960, 540]);
                orvett::capture_png(scene, 960, 540, format!("{d}/{name}.png"))?;
            }
            Ok(())
        };
    app.run_ticks(1)?;
    capture(app, scene, "meadow_start")?;
    let places = *app.world().resource::<Places>().unwrap();
    let mut start = places.start;
    let mut steps = 0;
    for cell in places.gems.into_iter().chain([places.exit]) {
        for key in route(app.world().resource::<TileMap>().unwrap(), start, cell)? {
            let input = app.world_mut().resource_mut::<Input>().unwrap();
            input.press(KeyCode::ShiftLeft);
            input.press(key);
            app.run_ticks(8)?;
            app.world_mut()
                .resource_mut::<Input>()
                .unwrap()
                .release(key);
            steps += 1;
            if steps == 5 {
                capture(app, scene, "meadow_gameplay")?;
            }
            if steps <= 28 {
                capture(app, scene, &format!("frame{steps:02}"))?;
            }
        }
        let s = state(app);
        if cell == places.gems[11] {
            assert_eq!(s.ticks, 881);
        }
        println!(
            "tick={} position={} blocked={} gems={} won={}",
            s.ticks,
            s.position,
            s.blocked,
            s.count(),
            s.won
        );
        if cell != places.exit {
            assert_eq!(s.position, point(cell));
            assert!(!s.won);
        }
        start = cell;
    }
    assert_eq!(state(app).count(), COUNT);
    assert!(state(app).won);
    assert_eq!(state(app).ticks, 1093);
    capture(app, scene, "meadow_victory")?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    pub(super) fn session() -> (App, Scene) {
        setup(WindowSize {
            width: 960,
            height: 540,
        })
        .unwrap()
    }
    #[test]
    fn missing_marker_is_a_level_error() {
        let json = include_str!("../../assets/meadow.json").replace("gem09", "missing");
        let map = TileMap::from_json(json.as_bytes()).unwrap();
        assert_eq!(
            Places::read(&map).err().as_deref(),
            Some("missing Meadow object gem09")
        );
    }
    fn tap(a: &mut App, key: KeyCode) {
        a.world_mut().resource_mut::<Input>().unwrap().press(key);
        a.run_ticks(1).unwrap();
        a.world_mut().resource_mut::<Input>().unwrap().release(key);
    }
    #[test]
    fn repeat_victory_by_input_only() {
        let mut results = Vec::new();
        for _ in 0..2 {
            let (mut a, mut s) = session();
            play(&mut a, &mut s, None).unwrap();
            results.push(state(&a));
            tap(&mut a, KeyCode::KeyR);
            assert_eq!(state(&a), State::default());
        }
        assert_eq!(results[0], results[1]);
    }
    #[test]
    fn pause_freezes_motion_and_reset_restores_pickups() {
        let (mut a, _) = session();
        tap(&mut a, KeyCode::KeyP);
        a.world_mut()
            .resource_mut::<Input>()
            .unwrap()
            .press(KeyCode::KeyD);
        a.run_ticks(48).unwrap();
        assert!(state(&a).paused);
        assert_eq!(state(&a).position, point((16, 13)));
        tap(&mut a, KeyCode::KeyP);
        a.run_ticks(48).unwrap();
        assert_eq!(state(&a).count(), 1);
        tap(&mut a, KeyCode::KeyR);
        assert_eq!(state(&a).count(), 0);
        assert!(
            a.world()
                .query_pair::<Gem, Sprite>()
                .all(|(_, _, s)| s.visible)
        );
    }
}

#[test]
fn pond_stops_held_run_input() {
    let (mut a, _) = tests::session();
    let i = a.world_mut().resource_mut::<Input>().unwrap();
    i.press(KeyCode::ShiftLeft);
    i.press(KeyCode::KeyD);
    a.run_ticks(40).unwrap();
    let i = a.world_mut().resource_mut::<Input>().unwrap();
    i.release(KeyCode::KeyD);
    i.press(KeyCode::KeyW);
    a.run_ticks(40).unwrap();
    assert!(state(&a).blocked);
    assert_eq!(state(&a).position.y, -13. * TILE - 11.);
}
