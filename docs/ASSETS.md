# Original example art

The source for the new examples is included under the repository [MIT license](../LICENSE). No external art or fonts are downloaded. The following paths are relative to crates/orvett/examples.

- hero/mod.rs contains a hand-drawn pixel mask, palette and pose offsets. It generates a 180×24 sheet of nine 20×24 frames in memory. The three groups show idle breathing, a walking stride and a faster forward-leaning run.
- meadow/art.rs builds a seeded-by-coordinate grass pattern, paths, ponds and lilies. Integer pixel stamps draw the tree, rocks, fence, gate, shadow and gem.
- meadow/ui.rs defines the 5×7 glyphs and bordered HUD panels.
- arena/mod.rs generates the collider markers and their edge shading.

To regenerate the README screenshot, run `cargo run -p orvett --features render --example meadow -- --offscreen docs/images/meadow.png 960 540 1`. The example writes pixels read back from Orvett's offscreen target.
