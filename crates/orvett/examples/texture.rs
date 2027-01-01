mod demo;
mod patterns;
use orvett::prelude::*;
fn main() -> demo::Result {
    let mut scene = Scene::clear([0.005, 0.01, 0.032]);
    scene.camera = Some(Camera2D::default());
    scene
        .quads
        .push(TexturedQuad::new(patterns::checker(), Vec2::splat(360.)));
    demo::run(App::default(), scene)
}
