use orvett::prelude::*;
fn main() -> Result<(), AssetError> {
    let mut s = AssetServer::new(concat!(env!("CARGO_MANIFEST_DIR"), "/assets"))?;
    let h = s.load::<String>("meadow.json")?;
    s.reload(&h)?;
    println!("{} bytes after reload", s.get(&h)?.len());
    assert!(s.unload(&h));
    assert!(s.get(&h).is_err());
    Ok(())
}
