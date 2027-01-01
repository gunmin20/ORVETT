# Sprites

Run `cargo run -p orvett --features render --example sprite_playground` from the repository root. Move the courier with WASD or arrow keys, scroll to zoom, press R to reset or Escape to exit. The camera follows the courier. Trees, mushrooms and gems are decorative. Movement is bounded, without collision or pickup logic.

## Spawn an entity

Enable the facade's `render` feature. This example demonstrates extraction without opening a window.

```rust
use orvett::prelude::*;

let mut app = App::default();
let world = app.world_mut();
world.insert_resource(Camera2D::default());
let entity = world.spawn();
let image = Texture::rgba(1, 1, vec![255, 164, 48, 255]).unwrap();
let mut sprite = Sprite::new(image);
sprite.size = Vec2::new(80.0, 48.0);
sprite.anchor = Vec2::new(0.5, 1.0);
world.insert(entity, sprite).unwrap();
world.insert(entity, Transform2D::default()).unwrap();

let mut scene = Scene::clear([0.02, 0.04, 0.08]);
scene.extract(world);
assert_eq!(scene.textured_draws().count(), 1);
```

Call `run_rendered(&mut app, WindowConfig::default(), scene)` on the main thread for a window. For a single image call `orvett::capture_png(&scene, 960, 540, "frame.png")` after extraction. For animation, update Transform2D in FixedUpdate. The host extracts the latest pose on redraw.

## Layering

Sprite::new uses texture dimensions in world units. Anchor (0,0) is the upper left, (0.5,0.5) the center and (1,1) the lower right. Flipping changes the image inside that rectangle. Color multipliers are linear RGBA. A hidden sprite or one missing Transform2D is skipped. Remove a sprite by despawning its entity or removing its component.

Static quads draw before sprites. Higher order values appear later. Equal values use entity order, which is specific to the live world. Adjacent instances sharing a texture and filter use one draw without rearranging transparent layers.

## Modify the playground

Edit the pixel rows and color palette in `crates/orvett/examples/playground/art.rs`. Each character represents one texel and a dot is transparent. The terrain function generates alternating tiles and a river. The setup function in `sprite_playground.rs` places the sprites. Its fixed system normalizes movement, controls facing and updates the camera. See [input](INPUT.md) and [2D rendering](RENDERING.md).
