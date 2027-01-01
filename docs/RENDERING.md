# 2D rendering

Enable the facade's `render` feature. Run `cargo run -p orvett --features render --example transform_2d` or replace the example name with `camera_2d`. Add `-- --smoke` to exit at tick 30 or `-- --offscreen output.png 640 480 8` for a capture after eight ticks.

## Coordinates

World +X points right and +Y up. Local vertices use column vectors. The model matrix is translation times counterclockwise rotation in radians times local scale. Camera2D::view translates by minus the camera position. At zoom one the orthographic projection spans 540 vertical units and 540 × width / height horizontal units. Clip position is projection × view × model × local. The viewport uses physical pixels from the upper left with +Y down. Pixel centers lie at half integers. Screen coordinates may fall outside the viewport. Both conversion methods return CameraError for zero dimensions or nonfinite results. Projection also checks that the inverse scale and scaled camera position fit in f32 for this viewport. Failed zoom changes leave the previous value intact.

Use a Camera2D resource and associate a mesh with an entity through mesh.entity. The host reads Transform2D on redraw. For manual capture call scene.extract(app.world()) before capture. A missing bound transform collapses the mesh. A scene without a camera uses the original clip-space projection. One camera is active per scene. Multiple views can use independent Camera2D values. Uniform buffers are persistent and receive updates when composed matrices change.

## Images

Use Texture::png on file bytes or Texture::rgba on packed RGBA8 rows. The first pixel is at UV (0,0) in the upper left. Supply sRGB color and straight alpha. Embedded color profiles are not converted. Decoded images are limited to 16,777,216 pixels, subject to device dimension limits. Upload uses Queue::write_texture so rows need no 256-byte padding. The sampler clamps edges and defaults to nearest filtering. Use with_filter(Filter::Linear) for smooth interpolation.

Push a TexturedQuad into Scene::quads. A quad uses a centered unit rectangle and a size in local units. Tints are linear RGBA. Textures are sampled in linear space, blended with straight alpha and encoded for an sRGB target. The host draws colored meshes, then textured quads in insertion order. Cloned textures share CPU pixels. Consecutive quads with the same image and filter share a draw. The instance buffer grows geometrically and is reused.

Try `texture`, `texture_filtering` (nearest left, linear right) and `alpha_blending` with the same command line as camera_2d. Their inputs are generated in Rust.
