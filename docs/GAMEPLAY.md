# Orvett Meadow

Run from the repository root on stable Rust with a native window and a compatible adapter. Linux uses Vulkan.

```sh
cargo run -p orvett --features render --example meadow
```

Collect twelve floating gems, then enter the gate in the northeast. WASD or the arrow keys move, either Shift key runs, the wheel zooms and P pauses. Press R to start over at the crossroads or Escape to quit. Movement uses three world units per fixed tick, six when running. Diagonals are normalized. The follow camera stops at the map boundary.

## Change the example

Start with [meadow.rs](../crates/orvett/examples/meadow.rs). Its fixed system reads Input, moves the circular collider, consumes trigger IDs, updates the character and positions the HUD. Game rules live under crates/orvett/examples. The renderer reads ordinary ECS sprites. The engine has no Meadow-specific schedule or game state.

- Edit terrain and the named start, exit and gem coordinates in [meadow.json](../crates/orvett/assets/meadow.json). [meadow.scene.json](../crates/orvett/assets/meadow.scene.json) selects this map and the initial camera. Keep the 40×28 dimensions and zero origin. Tile centers are 48 world units apart. Rows advance downward, so world Y decreases. Keep the twelve gems on accessible cells. Changing their count also requires editing the HUD and bit mask.
- [Artwork](ASSETS.md) uses generated RGBA textures. Sprite order follows the feet of actors and the base of scenery. The shadow sits behind the player. Gems draw above foliage for readability.
- meadow/ui.rs rasterizes a small built-in bitmap alphabet into reusable panels. This example has no general-purpose UI toolkit.
- meadow/replay.rs finds a cardinal path between each pair of goals using breadth-first search. Each move presses Shift and a direction for eight simulation ticks. The script never teleports the character or sets collection bits. Run the test again after map edits.

## Inspect and repeat

```sh
cargo run -p orvett --features render --example meadow -- --scripted
cargo run -p orvett --features render --example meadow -- --scripted captures
cargo run -p orvett --features render --example meadow -- --offscreen start.png 1280 720 1
cargo run -p orvett --features render --example meadow -- --smoke
```

Without a directory, scripted mode runs without creating a window or adapter. It still compiles the render feature. With a directory it also writes start, gameplay, victory and the first 28 motion samples at 960×540. PNG output requires an adapter. Offscreen takes a path, width, height and tick count. Smoke opens a window and stops on tick 30.

After each waypoint inspect the State resource for position, blocked flag, collected bits, active ticks and victory. The application clock continues across pause and victory. The game clock stops. Replay compares two independent final states and checks intermediate gem coordinates. It exercises one route and makes no guarantee of cross-platform floating-point determinism.

Set ORVETT_MEADOW_ASSETS to a directory containing meadow.scene.json and meadow.json to play a copy of the level without editing the checkout. The example checks the camera, map geometry, obstacle palette and required markers before spawning. The scripted route reports unreachable goals. Its exact timing assertions are specific to the bundled level.
