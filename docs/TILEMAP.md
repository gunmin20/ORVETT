# Tile maps

The version 1 JSON [Meadow map](../crates/orvett/assets/meadow.json) uses one printable ASCII key per cell and a dot for empty cells. Rows stay readable in diffs. A common JSON parser also serves the scene format. Objects use named coordinate pairs, metadata stores strings, and tile definitions optionally provide collider half-extents and a trigger flag.

Positive rows go down towards negative Y. The origin is the first signed tile coordinate. Cells include the left and top edges and exclude right and bottom. Map bounds and view bounds are half-open. Up to 32 layers share four million cells (4,194,304 maximum), dimensions up to 8192 and a file limit of 8 MiB. Layers sort by increasing order on load. Resize preserves the upper left and refuses to discard named objects.

Use TileMap::new or from_json, set with Some(id) or None, then consume take_dirty per layer. Visibility affects drawing only. Pass camera position and world half-extents to view and iterate visible to build a list of textured quads. Rebuild when the view or dirty regions change. The tilemap_culling example uses a fixed camera and retains its visible quads. Meadow bakes the ground once, then places independent scenery sprites above it.

```sh
cargo run -p orvett --features render --example tilemap_layers
cargo test -p orvett-tilemap
```
