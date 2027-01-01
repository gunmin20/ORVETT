# Development

Install Git and rustup. Enter the repository and run `rustup show`, `rustc -Vv` and `cargo -V`. If required, run `rustup toolchain install stable --profile minimal --component rustfmt,clippy` while online. The project follows stable and sets no separate minimum compiler version.

Use `cargo check -p orvett-ecs` during storage changes and `cargo test -p orvett` for public API tests. Run `cargo doc --workspace --no-deps` to generate local documentation under `target/doc/orvett/index.html`. See [Testing](TESTING.md) before committing.

To try a game in this workspace, create a binary under `examples/` using the manifest pattern from `hello_orvett`. From a separate Cargo project use a path dependency pointing to `crates/orvett`. No registry publication is required.

## Desktop dependencies and offline builds

The default facade uses CPU-side render data, glam, PNG decoding and JSON support. The audio feature adds hound. Live Meadow effects can use a separately installed ffplay. Cargo resolves optional dependencies for the workspace lockfile, so an entirely empty Cargo cache can fail offline even with the window feature off. With network access, run `cargo fetch --locked` first. To limit downloads use `cargo fetch --locked --target x86_64-unknown-linux-gnu` on Linux x86_64 or substitute your target. Keep Cargo.lock and the Cargo cache available to subsequent offline builds. Runtime simulation needs no network.

Enable the desktop host with `orvett = { workspace = true, features = ["window"] }` in a workspace binary. The lockfile currently selects winit 0.30.13. Use a desktop with the relevant runtime libraries. On Linux the tested path is X11 with libX11, libXi and libxkbcommon including X11 support. Native Wayland display is unverified. The example submits no graphics buffers, so use X11 for a visible window.

Enable `render` for wgpu 24 and the desktop host. On Debian Linux install a Vulkan loader and suitable ICD. Mesa's mesa-vulkan-drivers package supplies lavapipe for CPU rendering. Xvfb and xauth are needed only for virtual X11 window tests. A software adapter is sufficient for [offscreen verification](TESTING.md#optional-rendering). No driver is needed to run the normal test suites.

## Playable 2D

Try [Meadow](GAMEPLAY.md) with `cargo run -p orvett --features render --example meadow`. Its controls, map, bitmap generation and replay live in crates/orvett/examples. For an adapter-free edit cycle run `cargo test -p orvett-collision` and `cargo test -p orvett --features render --example meadow`. The latter compiles optional dependencies but only runs the simulation.
