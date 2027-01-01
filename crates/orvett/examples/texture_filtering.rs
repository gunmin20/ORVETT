mod demo;
mod patterns;
use orvett::prelude::*;
fn main() -> demo::Result {
    let mut scene = Scene::clear([0.005, 0.01, 0.032]);
    scene.camera = Some(Camera2D::default());
    let pixels = patterns::checker();
    for (x, filter) in [(-210., Filter::Nearest), (210., Filter::Linear)] {
        let mut quad = TexturedQuad::new(pixels.clone().with_filter(filter), Vec2::splat(360.));
        quad.transform.translation.x = x;
        scene.quads.push(quad);
    }
    demo::run(App::default(), scene)
}
