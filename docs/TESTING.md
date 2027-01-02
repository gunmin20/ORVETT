# Testing

From the repository root with stable Rust installed, run the following locally.

```sh
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace
cargo doc --workspace --no-deps
cargo run -p hello_orvett
cargo run -p headless
cargo run -p diagnostics
cargo run -p inspection
cargo run -p registration
cargo run -p scenario
cargo run -p scenario --bin presentation
```

On Linux, use `unset DISPLAY WAYLAND_DISPLAY` and `export CARGO_NET_OFFLINE=true` first to reproduce Cloud checks. The hello example should print positions 2, 4 and 6 then stop. The headless example should print `ticks=500 distance=1500` and exit successfully. Logs use stderr.

Core tests cover invalid configuration, fractional carry, catch-up and overflow. ECS tests cover slot reuse, generation exhaustion, foreign IDs, cleanup, queries and resources. Integration tests exercise stage order, exit boundaries, plugin setup, repeated runs, log output and the public prelude. Use controlled durations and assert state. Keep future graphical tests opt-in and separate.

The diagnostics example asserts nine due ticks, two executed, five dropped, two cancelled, none pending and 25 ms remaining. Regression tests include Duration::MAX at 1 GHz, capped frames followed by explicit batches, cancellation during catch-up, startup exit, failed updates and multiple cleanup failures.

## ECS benchmark

Run `cargo run --release -p ecs_bench > results.csv` separately. Expect a header and 12 data rows. A failed state check aborts the run. Repeat on the same machine before interpreting changes. Unit tests exercise empty and partial sparse groups and percentile calculations. Integration tests cover lookup order, recycled slots, missing types and partially overlapping equal-length columns. Never gate correctness on elapsed time.

## Compare pair traversal strategies

Run the timing test separately so routine tests only exercise correctness. The benchmark uses the same implementation as public queries and forces both plans internally.

```sh
cargo test --release -p orvett-ecs --lib compare_pairs -- --ignored --nocapture > pairs.log
```

On Linux, extract CSV with `grep -E '^(large,|[0-9]+,)' pairs.log > pairs.csv`. Check the test exited successfully and expect a header and 54 rows. Repeat three times on an idle machine. See [Performance](PERFORMANCE.md) for the input layout and units. Normal workspace tests cover the selection boundary, both argument orders, empty and disjoint inputs, and agreement with direct lookup.

## Inspection and clustered queries

The inspection example reports two live entities, then one. Both checkpoints retain two registered component types and one resource. Temporary falls from one instance to zero. Tests cover exhausted generations, slot reuse, repeated churn, resource replacement, independent worlds, non-cloneable values and shutdown.

Run `cargo test --release -p orvett-ecs --lib clustered_pairs -- --ignored --nocapture` separately. Expect 36 rows covering prefix and suffix layouts. Run both manual comparisons with `cargo test --release -p orvett-ecs --lib -- --ignored --test-threads=1`.

## Registration

Run `cargo test -p orvett --test registration` for state transitions, unchanged schedules, release of captured values, and legacy panic behavior. The registration example rejects a late Update system after two ticks. The existing counter continues for three more ticks and prints `ticks=5 count=5`. Its output test runs under the workspace suite.

## Reproducible scenario

Run from the workspace root with no graphics service.

```sh
cargo test -p orvett --test batches
cargo test -p scenario
cargo test --release -p scenario
cargo run -p scenario
cargo run -p scenario -- examples/scenario/inputs.txt
```

The no-argument demo succeeds when the baseline matches across batches and the intentionally changed input first diverges at tick 7. The expected (position, velocity) is (7, -2) and the changed state is (8, -1). Supplying a candidate enables strict comparison. The last command above exits 0. Running `cargo run -p scenario -- examples/scenario/changed.txt` intentionally exits 2. An unreadable or malformed file or extra argument exits 1.

Use a UTF-8 file with one tick and one i32 velocity change per nonempty row. Comments begin with #. Ticks must increase strictly within 1–12. Empty files apply no impulses. The baseline is compiled from inputs.txt, so edit a separate copy for experiments.

Tests compare the complete expected trajectory, all 2,048 partitions of twelve ticks into positive batches, and six elapsed-time frames including fractional carry and catch-up. Additional cases exercise zero-sized batches, changes at each tick, extreme inputs, temporary divergence with reconvergence, and repeat runs in separate processes. Mixed manual and batch stepping, early exit and registration rejection are covered by the application integration tests.

## Presentation

Run `cargo test -p scenario --bin presentation` for the five focused tests. The headless binary runs seven frames of 50, 100, 25, 225, 975, 25 and 300 ms at 10 Hz, capped at four ticks per frame. The third frame has no fixed update and displays 1.50 while the player stays at 2. The fifth drops five intervals, executes four and displays 5.50 between 7 and 5. All 12 checkpoints match the reference.

The tests also compare schedules of 48 × 25 ms, 12 × 100 ms and 3 × 400 ms. They verify zero delta, exact boundaries, reverse motion, exit during catch-up and unchanged world counts. The capped schedule supplies an additional 500 ms to account for five dropped intervals.

## Desktop host

After [caching dependencies](DEVELOPMENT.md), keep DISPLAY and WAYLAND_DISPLAY unset for these tests.

```sh
cargo test --workspace --all-features
# Focused camera and window regressions without a display or adapter
cargo test -p orvett-window -p orvett-render --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo doc --workspace --all-features --no-deps
cargo tree -p orvett --no-default-features
```

The last command should show local packages, glam, PNG and JSON dependencies without wgpu, winit or hound. Driver tests inject timestamps to check ordinary resize, zero-size pause, suspension, elapsed time, bounded catch-up, failure and shutdown. Validation tests reject invalid host requests before an OS event loop is created.

For a separate desktop smoke test run `cargo run -p orvett --features window --example window -- --smoke`. Expect one startup and one shutdown after three fixed ticks. On Linux with Xvfb and xauth installed, use `xvfb-run -a cargo run -p orvett --features window --example window -- --smoke`. Run without the smoke argument in a desktop session to verify resize and close. Check that the terminal reports updated physical dimensions and exactly one closed line. Timing and total frame count may vary.

## Optional rendering

Use a desktop driver or install Mesa Vulkan drivers on Linux. To isolate lavapipe set `VK_DRIVER_FILES` to the installed lvp ICD JSON file. Set XDG_RUNTIME_DIR to a private user directory. A display is optional for texture readback.

```sh
cargo test -p orvett-render --features gpu -- --ignored --nocapture --test-threads=1
cargo run -p orvett --features render --example clear_color -- --offscreen frame.png
xvfb-run -a cargo run -p orvett --features render --example clear_color -- --smoke
```

Smoke mode requests exit at tick 30. Check stderr for the adapter, backend and driver. The GPU tests include a 65-pixel-wide image to check removal of copy padding.

Replace `clear_color` with `triangle`, `quad` or `multiple_shapes` for the other scenes. Capture uses a 960×540 RGBA sRGB target. For a manual resize check, run without arguments, resize to 640×360 and close normally. Expect the background to fill the client area and geometry to scale. The opt-in tests check gradient channels away from triangle edges, shader and pipeline errors and both halves of overlapping indexed quads.

On Linux run `sh scripts/check-vulkan.sh` with a working Vulkan adapter. It hides EGL vendors, verifies capture, then hides Vulkan drivers too and requires the missing-adapter diagnostic and exit code 1.

## Interactive 2D

Run `cargo check --workspace --all-targets --all-features` and `git diff --check` in addition to the checks above. Ordinary tests cover input transitions across updates and fixed ticks, coordinate conversion, sprite extraction and PNG decoding. The demo has a separate control test.

```sh
cargo test -p orvett --features render --example sprite_playground
cargo test -p orvett --features render --test camera -- --ignored --nocapture
cargo test -p orvett --features render --example sprite_playground -- --ignored --nocapture
cargo build -p orvett --features render --examples
for example in window clear_color triangle quad multiple_shapes transform_2d camera_2d keyboard_input mouse_input interactive_shapes texture texture_filtering alpha_blending sprite_playground
do
    xvfb-run -a "target/debug/examples/$example" --smoke
done
for size in 960x540 1920x1080 3440x1440
do
    target/debug/examples/sprite_playground --offscreen "sprite-$size.png" "${size%x*}" "${size#*x}"
done
```

The two ignored commands need an adapter. Projection tests measure square bounds after eight ticks at four aspect ratios with one-pixel rounding tolerance. The playground test compares full RGBA frames before and after twenty ticks of injected D input. In a live window hold D, scroll, tap R and press Escape. Verify that the terrain moves, zoom changes, reset restores the starting composition and Escape runs shutdown. For a manual focus check, release D outside the window and return.

## Atlas, animation and sizing

Run `cargo test -p orvett-render` for tick and region validation. The camera adapter suite above includes linear filtering, flipped non-square regions and an off-center anchor. Run `cargo test -p orvett --features render --test scale -- --ignored --nocapture` on an adapter to measure extraction and full offscreen readback.

## Meadow and collision

```sh
cargo check --workspace --all-targets --all-features
cargo build --workspace --release
cargo test -p orvett-collision
cargo test --release -p orvett-collision --test contacts -- --ignored --nocapture
cargo test -p orvett --features render --example meadow
cargo run -p orvett --features render --example meadow -- --scripted
git diff --check
```

The replay must collect twelve items through input and win at the gate twice with matching final state. Additional tests hold movement against the pond and pause, collect and restart. The release probe compares sweep pruning and brute force on separated circles.

With an adapter, use the [capture commands](GAMEPLAY.md) and verify 960×540, 1280×720, 1920×1080, 2560×1440 and 3440×1440. Run the seven additional window smoke tests on Linux with Xvfb.

```sh
for example in sprite_atlas sprite_animation animated_character collision_basic collision_trigger collision_playground meadow
do
  xvfb-run -a target/debug/examples/$example --smoke
done
```

## Foundation regression checks

```sh
cargo test -p orvett-tilemap
cargo test -p orvett-assets
cargo test -p orvett-scene
cargo test -p orvett-audio
cargo test -p orvett --features render,audio --example meadow
cargo test --release -p orvett-scene --test scale -- --ignored --nocapture
for name in asset_loading asset_cache asset_reload scene_roundtrip; do
  cargo run -p orvett --example "$name"
done
for name in audio_basic audio_mixer audio_offline; do
  cargo run -p orvett --features audio --example "$name" -- effects.wav
done
cargo build -p orvett --features render --examples
for name in tilemap_basic tilemap_layers tilemap_collision tilemap_culling scene_loading scene_switching; do
  target/debug/examples/$name --offscreen "$name.png" 960 540 14
  xvfb-run -a target/debug/examples/$name --smoke
done
```

The final loop requires an adapter and Xvfb. Test the original map before edits. The input route must collect all twelve gems at tick 881 and win at tick 1093. Run the release probe without concurrent builds. See [optimization notes](OPTIMIZATION.md).
