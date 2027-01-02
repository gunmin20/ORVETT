use super::demo;
use orvett::prelude::*;
pub fn show(switch: bool) -> demo::Result {
    let mut app = App::default();
    let w = app.world_mut();
    let mut assets = AssetServer::new(concat!(env!("CARGO_MANIFEST_DIR"), "/assets"))?;
    let h = assets.load::<WorldScene>("gallery.scene.json")?;
    let original = assets.get(&h)?.clone();
    let mut manager = SceneManager::default();
    manager.switch(w, &mut assets, original)?;
    if switch {
        let (_, t) = w.query_mut::<Transform2D>().next().unwrap();
        t.rotation = 0.6;
        t.translation.x = 90.;
        let mut next = manager.capture(w)?;
        next.metadata.id = "tilted".into();
        manager.switch(w, &mut assets, next)?;
    }
    demo::run(app, Scene::clear([0.02, 0.05, 0.09]))
}
