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
```

On Linux, use `unset DISPLAY WAYLAND_DISPLAY` and `export CARGO_NET_OFFLINE=true` first to reproduce Cloud checks. The hello example should print positions 2, 4 and 6 then stop. The headless example should print `ticks=500 distance=1500` and exit successfully. Logs use stderr.

Core tests cover invalid configuration, fractional carry, catch-up and overflow. ECS tests cover slot reuse, generation exhaustion, foreign IDs, cleanup, queries and resources. Integration tests exercise stage order, exit boundaries, plugin setup, repeated runs, log output and the public prelude. Use controlled durations and assert state. Keep future graphical tests opt-in and separate.

The diagnostics example asserts nine due ticks, two executed, five dropped, two cancelled, none pending and 25 ms remaining. Regression tests include Duration::MAX at 1 GHz, capped frames followed by explicit batches, cancellation during catch-up, startup exit, failed updates and multiple cleanup failures.

## ECS benchmark

Run `cargo run --release -p ecs_bench > results.csv` separately. Expect a header and 12 data rows. A failed state check aborts the run. Repeat on the same machine before interpreting changes. Unit tests exercise empty and partial sparse groups and percentile calculations. Integration tests cover lookup order, recycled slots, missing types and partially overlapping equal-length columns. Never gate correctness on elapsed time.
