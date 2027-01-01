# Original example art

The source for the new examples is included under the repository [MIT license](../LICENSE). No external art or fonts are downloaded. The following paths are relative to crates/orvett/examples.

- hero/mod.rs contains a hand-drawn pixel mask, palette and pose offsets. It generates a 180×24 sheet of nine 20×24 frames in memory. The three groups show idle breathing, a walking stride and a faster forward-leaning run.
- meadow/art.rs builds a seeded-by-coordinate grass pattern, paths, ponds and lilies. Integer pixel stamps draw the tree, rocks, fence, gate, shadow and gem.
- meadow/ui.rs defines the 5×7 glyphs and bordered HUD panels.
- arena/mod.rs generates the collider markers and their edge shading.

To regenerate the README screenshot, run `cargo run -p orvett --features render --example meadow -- --offscreen docs/images/meadow.png 960 540 1`. The example writes pixels read back from Orvett's offscreen target.

## Typed asset server (0.2.2)

Create AssetServer with a project directory. Load relative slash-separated paths with load::<String>, Vec<u8>, ImageAsset (PNG), Atlas, TileMap or ShaderSource. ShaderSource validates nonempty UTF-8. WGSL compilation remains a renderer responsibility. The checker image is generated from the same pixel formula in examples/patterns. An atlas JSON contains an image path and regions as [x,y,width,height].

A cache key pairs type and path. Paths reject absolute names, parent traversal and resolved targets outside the root. This is for trusted project directories, without concurrent symlink changes. Reads are synchronous and bounded at 64 MiB. A failed reload leaves the old value available. Reloading an image does not rebind existing sprites or atlas views. Reload dependent descriptors explicitly. unload invalidates all handles to the same entry. collect releases unleased entries and keeps shared texture payloads alive. stats reports file reads and estimated payload bytes, excluding allocator, container, metadata and GPU overhead.

Run cargo run -p orvett --example asset_cache, asset_loading or asset_reload. No window, device or renderer feature is needed.

## Load the Meadow map

Run the following from the workspace root with the orvett dependency. The [asset_loading example](../crates/orvett/examples/asset_loading.rs) resolves its directory at compile time. When distributing a standalone binary, ship the assets directory alongside it and pass its runtime path instead.

```rust
use orvett::prelude::*;

fn main() -> Result<(), AssetError> {
    let mut server = AssetServer::new("crates/orvett/assets")?;
    let map = server.load::<TileMap>("meadow.json")?;
    println!("{:?}", server.get(&map)?.config());
    Ok(())
}
```
