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
