use orvett::prelude::*;
fn main() -> Result<(), AssetError> {
    let mut s = AssetServer::new(concat!(env!("CARGO_MANIFEST_DIR"), "/assets"))?;
    let a = s.load::<ImageAsset>("checker.png")?;
    let b = s.load::<ImageAsset>("checker.png")?;
    assert_eq!(a.id(), b.id());
    assert_eq!(s.stats().reads, 1);
    println!("{:?}", s.stats());
    drop((a, b));
    s.collect();
    assert_eq!(s.stats().count, 0);
    Ok(())
}
