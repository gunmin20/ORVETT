use orvett::prelude::*;
use std::time::Duration;
#[test]
fn edges_survive_empty_frames_and_only_reach_one_catch_up_tick() {
    let mut app = App::new(EngineConfig::new(10, 5).unwrap());
    let mut input = Input::default();
    input.press(KeyCode::KeyA);
    input.release(KeyCode::KeyA);
    input.scroll([0., 2.]);
    app.world_mut().insert_resource(input);
    for stage in [Stage::FixedUpdate, Stage::Update] {
        app.add_system(stage, move |w, c| {
            let i = w.resource::<Input>().unwrap();
            let first = if stage == Stage::Update {
                c.clock.frame() == 1
            } else {
                c.clock.tick() == 1
            };
            assert_eq!(i.just_pressed(KeyCode::KeyA), first);
            assert_eq!(i.just_released(KeyCode::KeyA), first);
            assert_eq!(i.wheel()[1], if first { 2. } else { 0. });
        });
    }
    app.step(Duration::from_millis(10)).unwrap();
    app.step(Duration::from_millis(300)).unwrap();
    assert_eq!(app.clock().tick(), 3);
}
