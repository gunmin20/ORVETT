use orvett::prelude::*;
fn main() -> Result<(), WindowError> {
    let mut app = App::default();
    let smoke = std::env::args().any(|s| s == "--smoke");
    app.add_system(Stage::Update, move |w, c| {
        let i = w.resource::<Input>().unwrap();
        if i.just_pressed(KeyCode::Escape) || (smoke && c.clock.tick() >= 30) {
            c.request_exit();
        }
        if i.mouse_delta() != [0.; 2]
            || i.wheel() != [0.; 2]
            || i.just_pressed(MouseButton::Left)
            || i.just_released(MouseButton::Left)
        {
            println!(
                "cursor={:?} delta={:?} wheel={:?} left={}",
                i.mouse_position(),
                i.mouse_delta(),
                i.wheel(),
                i.pressed(MouseButton::Left)
            );
        }
    });
    run_window(&mut app, WindowConfig::default())
}
