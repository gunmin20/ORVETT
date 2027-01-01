# Atlas animation

Run `cargo run -p orvett --features render --example animated_character`. Use arrows or WASD, Shift to run and Escape to exit. See sprite_atlas for all nine poses and sprite_animation for idle, walk and run together.

Texture::region accepts AtlasRegion in top-left pixels relative to the current view. Texture::size returns view dimensions. Texture::pixels and image_size refer to the full backing image. TextureAtlas::new validates an arbitrary region list. SpriteSheet::grid takes cell size, symmetric margin and gap as XY pixel pairs. Partial trailing cells are ignored. Invalid rectangles and indices return None.

Build an AnimationClip from nonempty AnimationFrames with positive tick durations. In FixedUpdate assign `sprite.texture = player.frame().texture.clone()` and then call `player.tick()`. Display size and anchor remain unchanged. Playback supports Once, Loop and PingPong. Set speed_percent to 50 for half speed. set_reverse restarts at the selected end. pause preserves elapsed time, stop rewinds and play restarts a finished clip. See the shared example code in crates/orvett/examples/hero.
