mod demo;
use orvett::prelude::*;
fn main() -> demo::Result {
    let mut server = AssetServer::new(concat!(env!("CARGO_MANIFEST_DIR"), "/assets"))?;
    let checker = server.load::<Texture>("checker.png")?;
    let mut scene = Scene::clear([0.005, 0.01, 0.032]);
    scene.camera = Some(Camera2D::default());
    scene.quads.push(TexturedQuad::new(
        server.get(&checker)?.clone(),
        Vec2::splat(360.),
    ));
    demo::run(App::default(), scene)
}
