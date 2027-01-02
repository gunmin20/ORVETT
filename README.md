# Orvett Engine

[한국어](README.ko.md) · [Project status](docs/PROJECT_STATUS.md) · [Roadmap](docs/ROADMAP.md)

A lightweight, modular, AI-native game engine written in Rust.

Orvett aims to let people and coding agents build, inspect and test games through the same engine APIs. Local games and simulations must work offline without telemetry, subscriptions or AI services.

## 0.2.5 · Phase 1 · unreleased

### Build a level

Load [layered maps](docs/TILEMAP.md) with the [asset cache](docs/ASSETS.md). Switch [scenes](docs/SCENE.md) by stable object ID. Try [offline WAV mixing](docs/AUDIO.md) without a device or add `audio` alongside `render` for experimental live Meadow effects through ffplay. See [measurements](docs/OPTIMIZATION.md) for culling and collision costs.

```sh
cargo run -p orvett --example asset_loading
cargo run -p orvett --example scene_roundtrip
cargo run -p orvett --features render --example tilemap_layers
cargo run -p orvett --features render --example scene_switching
cargo run -p orvett --features audio --example audio_offline -- effects.wav
```

### Orvett Meadow

![Orvett Meadow at the crossroads](docs/images/meadow.png)

Collect 12 gems and reach the northeast gate. Move with WASD or arrows, hold Shift to run and scroll to zoom. P pauses, R restarts and Escape exits. The first command opens the game. The second plays through it using injected keys without a display or GPU.

```sh
cargo run -p orvett --features render --example meadow
cargo run -p orvett --features render --example meadow -- --scripted
```

[Modify the map and replay](docs/GAMEPLAY.md) · [Original pixel art](docs/ASSETS.md)

### More 2D examples

See [2D collision](docs/COLLISION.md) for swept movement and triggers.

Try [fixed-tick animation](docs/ANIMATION.md) with `cargo run -p orvett --features render --example animated_character`.

Play the courier demo with WASD or the arrow keys. Scroll to zoom, press R to reset and Escape to exit. Moving the cursor outside the window preserves pending wheel input. The example builds its pixel art locally and uses the same ECS, input and rendering API as a game.

```sh
cargo run -p orvett --features render --example sprite_playground
cargo run -p orvett --features render --example sprite_playground -- --offscreen courier.png 1920 1080
```

![Courier at the river crossing](docs/images/sprite_playground.png)

Start with the [sprite example](docs/SPRITES.md), then explore [input injection](docs/INPUT.md) and [cameras and textures](docs/RENDERING.md). Rendering needs Vulkan on Linux. Offscreen capture still needs an adapter.

Orvett runs headless simulations by default and offers an optional desktop window host. It includes a custom generational ECS, typed resources, ordered systems, startup plugins, explicit frame timing, bounded fixed updates and structured lifecycle logs. APIs may change. Physics, networking, procedural generation, an editor and AI inspection tools are planned.

Applications import the `orvett` facade. `orvett-app` owns the schedule, a clock from `orvett-core` and a world from `orvett-ecs`. See [Architecture](docs/ARCHITECTURE.md).

## Run locally

Install [rustup](https://rustup.rs/) and Git. The toolchain file selects stable Rust, rustfmt and Clippy. The default engine builds without compiling winit. Cargo may need registry access on a fresh machine, including for optional dependency metadata. See [offline setup](docs/DEVELOPMENT.md).

```sh
git clone https://github.com/gunmin20/orvett.git
cd orvett
cargo build --workspace
cargo test --workspace
cargo run -p hello_orvett
cargo run -p headless
cargo run -p diagnostics
```

Use a checkout containing the foundation. The first example exits at frame 3. The second asserts a distance of 1,500 after 500 ticks. All three run without a display.

## Optional GPU rendering

Run `cargo run -p orvett --features render --example clear_color`. Append `-- --offscreen frame.png` to render without a window. Both paths require a compatible adapter. The default build needs neither wgpu nor winit.
Use `--example triangle` for an interpolated three-color WGSL triangle.

Try `--example quad` for an indexed rectangle or `--example multiple_shapes` for overlapping meshes. With `render`, pass a scene to `run_rendered(&mut app, WindowConfig::default(), Scene::triangle())`. Without a camera, mesh positions remain in clip space and resizing scales the image with the window.

![Multiple indexed meshes rendered with Vulkan lavapipe](docs/images/multiple_shapes.png)

[Clear color](docs/images/clear_color.png) · [Triangle](docs/images/triangle.png) · [Quad](docs/images/quad.png) · [Graphics checks](docs/TESTING.md#optional-rendering)

## Open a desktop window

On a desktop, run `cargo run -p orvett --features window --example window`. Close the window to shut down. Append `-- --smoke` for automatic shutdown after three fixed ticks. The window example creates a blank window and reports client size changes in the terminal.

With the `window` feature enabled, run the host once from the main thread.

```rust
use orvett::prelude::*;

fn main() -> Result<(), WindowError> {
    let mut app = App::default();
    run_window(&mut app, WindowConfig::default())
}
```

## Count simulation ticks

In a workspace binary with `orvett.workspace = true` under `[dependencies]`, use the following main function.

```rust
use orvett::prelude::*;

fn main() -> Result<(), EngineError> {
    let mut app = App::default();
    app.world_mut().insert_resource(0_u64);
    app.add_system(Stage::FixedUpdate, |world, _| {
        *world.resource_mut::<u64>().unwrap() += 1;
    });
    app.run_ticks(10)?;
    app.shutdown()?;
    assert_eq!(app.world().resource::<u64>(), Some(&10));
    Ok(())
}
```

## Platforms and contributions

Linux x86_64 passed headless checks and an X11 window smoke test under Xvfb in Codex Cloud. Rendering was checked with Mesa Vulkan software rendering only. Windows x86_64 and macOS on Apple Silicon and x86_64 are unverified targets. Android and WebAssembly are future targets.

Read [Contributing](CONTRIBUTING.md), run the [checks](docs/TESTING.md) and submit a focused pull request with tests and documentation. [MIT license](LICENSE).

## Inspect timing and handle failures

The diagnostics example simulates a late frame. Read `app.clock().diagnostics()` after stepping or `ctx.clock.diagnostics()` in a system. Of nine due ticks, five exceed the limit, two execute and two are cancelled on exit. Each frame replaces the counts.

Use `add_fallible_system` for systems returning `Result<(), E>` where E implements Display. The host returns `EngineError::Systems` after cleanup. When migrating from 0.0.1, handle `app.shutdown()?` and borrow or clone errors where needed because EngineError no longer implements Copy.

## Measure ECS workloads

Run `cargo run --release -p ecs_bench` for CSV timing summaries of spawn, despawn, updates and three pair queries. Each sample verifies its results outside the timed sections. Pair queries preserve entity and tuple order while selecting a traversal based on component counts. See [Performance](docs/PERFORMANCE.md) for the inputs, limitations and recorded Cloud measurements.

In 0.0.4, pair queries merge ordered columns when the smaller holds at least a quarter as many entries as the larger. Below that ratio they scan the smaller column and look up each key. The [comparison procedure](docs/TESTING.md) includes disjoint sets and columns differing by one entry.

## Inspect a world

Run `cargo run -p inspection` to compare counts before and after a temporary entity expires. For an existing app, use these read-only calls.

```rust
let world = app.world();
let totals = world.stats();
println!("live entities = {}", totals.entities);
for column in world.component_stats() {
    println!("{} = {}", column.type_name, column.count);
}
```

The totals include registered component types and current resources. For a specific component, `world.component_count::<T>()` returns `None` before registration and `Some(0)` when registered but empty. Inspection runs on demand and never reads component values.

## Handle late registration

Run `cargo run -p registration` to see an app reject a late reset and continue counting. When configuration timing depends on external input, use `try_add_plugin`, `try_add_system` or `try_add_fallible_system`. Each returns `Result<&mut App, RegistrationError>`. Only Ready accepts registration. Running and Stopped return the current state and, for systems, the requested stage.

The existing `add_*` methods still panic on late registration. A system accepted by `try_add_fallible_system` can later return an execution error, reported through `EngineError::Systems`.

## Replay a headless scenario

Run `cargo run -p scenario` to verify all 12 position and velocity checkpoints across independent apps. The demo then changes one input and confirms the first difference at tick 7.

To compare your own file, copy [inputs.txt](examples/scenario/inputs.txt), edit it and run `cargo run -p scenario -- candidate.txt`. Each line contains a tick from 1 to 12 and a signed velocity change, separated by whitespace. Use increasing ticks. Missing ticks add zero. The candidate is compared with the embedded baseline. Exit codes are 0 for a match, 2 for divergence and 1 for an input error. See [Testing](docs/TESTING.md) for details.

## Preview motion without a display

Run `cargo run -p scenario --bin presentation`. This second binary prints previous, current and displayed positions for seven frames. It checks all 12 simulation checkpoints against a separate run. The original `cargo run -p scenario` command still runs the input comparison.

Use `app.clock().interpolation_alpha()` after stepping to blend the two latest fixed-tick samples. At a tick boundary the weight is zero, so the display shows the previous position. This introduces one fixed interval of display latency. The example keeps display calculations outside the ECS and needs no graphics backend.
