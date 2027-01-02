use orvett::prelude::*;
fn main() -> Result<(), AssetError> {
    let mut server = AssetServer::new(concat!(env!("CARGO_MANIFEST_DIR"), "/assets"))?;
    let map = server.load::<TileMap>("meadow.json")?;
    println!("{:?}", server.get(&map)?.config());
    let atlas = server.load::<orvett_assets::Atlas>("checker.atlas.json")?;
    println!("{} frames", server.get(&atlas)?.len());
    Ok(())
}
