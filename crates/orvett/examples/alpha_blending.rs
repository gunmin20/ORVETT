mod demo;
use orvett::prelude::*;
fn main() -> demo::Result {
    let mut scene = Scene::clear([0.005, 0.01, 0.032]);
    scene.camera = Some(Camera2D::default());
    let mut pixels = Vec::new();
    for y in -64..=64 {
        for x in -64..=64 {
            let a = if x * x + y * y < 4096 { 180 } else { 0 };
            pixels.extend([255, 255, 255, a]);
        }
    }
    let disk = Texture::rgba(129, 129, pixels)?.with_filter(Filter::Linear);
    for (x, y, color) in [
        (0., 90., [1., 0.09, 0.25, 1.]),
        (-98., -70., [0., 0.96, 0.76, 1.]),
        (98., -70., [0.26, 0.2, 1., 1.]),
    ] {
        let mut quad = TexturedQuad::new(disk.clone(), Vec2::splat(302.));
        quad.transform.translation = Vec2::new(x, y);
        quad.tint = color;
        scene.quads.push(quad);
    }
    demo::run(App::default(), scene)
}
