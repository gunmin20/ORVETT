use orvett::prelude::*;
fn main() -> Result<(), SceneError> {
    let mut assets = AssetServer::new(concat!(env!("CARGO_MANIFEST_DIR"), "/assets"))?;
    let h = assets.load::<WorldScene>("gallery.scene.json")?;
    let json = SceneSerializer::encode(assets.get(&h)?)?;
    let mut world = World::default();
    let mut manager = SceneManager::default();
    manager.switch(
        &mut world,
        &mut assets,
        SceneLoader::parse(json.as_bytes())?,
    )?;
    assert_eq!(SceneSerializer::encode(&manager.capture(&world)?)?, json);
    println!("{json}");
    Ok(())
}
