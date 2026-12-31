# 2D rendering

Enable the facade's `render` feature. Run `cargo run -p orvett --features render --example transform_2d` or replace the example name with `camera_2d`. Add `-- --smoke` to exit at tick 30 or `-- --offscreen output.png 640 480 8` for a capture after eight ticks.

## Coordinates

World +X points right and +Y up. Local vertices use column vectors. The model matrix is translation times counterclockwise rotation in radians times local scale. Camera2D::view translates by minus the camera position. At zoom one the orthographic projection spans 540 vertical units and 540 × width / height horizontal units. Clip position is projection × view × model × local. The viewport uses physical pixels from the upper left with +Y down. Pixel centers lie at half integers. Screen coordinates may fall outside the viewport. Both conversion methods reject zero dimensions. Failed zoom changes leave the previous value intact.

Use a Camera2D resource and associate a mesh with an entity through mesh.entity. The host reads Transform2D on redraw. For manual capture call scene.extract(app.world()) before capture. A missing bound transform collapses the mesh. A scene without a camera uses the original clip-space projection. One camera is active per scene. Multiple views can use independent Camera2D values. Uniform buffers are persistent and receive updates when composed matrices change.
