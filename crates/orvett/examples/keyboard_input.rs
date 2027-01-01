use orvett::prelude::*;
fn main() -> Result<(), WindowError> {
    let mut app = App::default();
    let smoke = std::env::args().any(|s| s == "--smoke");
    app.add_system(Stage::Update, move |w, c| {
        let i = w.resource::<Input>().unwrap();
        if i.just_pressed(KeyCode::Escape) || (smoke && c.clock.tick() >= 30) {
            c.request_exit();
        }
        for k in [KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD] {
            if i.just_pressed(k) || i.just_released(k) {
                println!("{k:?} down={}", i.pressed(k));
            }
        }
    });
    run_window(&mut app, WindowConfig::default())
}
