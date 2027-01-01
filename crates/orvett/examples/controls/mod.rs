use orvett::prelude::*;
pub fn movement(i: &Input) -> Vec2 {
    use KeyCode::*;
    let axis = |a, b| i32::from(i.pressed(a) || i.pressed(b)) as f32;
    Vec2::new(
        axis(KeyD, ArrowRight) - axis(KeyA, ArrowLeft),
        axis(KeyW, ArrowUp) - axis(KeyS, ArrowDown),
    )
    .normalize_or_zero()
}
pub fn zoom(camera: &mut Camera2D, lines: f32) {
    let value = (camera.zoom() * 1.15_f32.powf(lines)).clamp(0.5, 4.);
    camera.set_zoom(value).expect("bounded zoom");
}
