# Headless ECS measurements

Run `cargo run --release -p ecs_bench > results.csv` from the workspace. No GPU or third-party crates are required. Record the Git revision, rustc -Vv, host and load conditions alongside each CSV. Use the same compiler, build profile and hardware for comparisons.

## Method

Each process runs 5 warmups and 31 measured samples per size, first 1,000 then 10,000 entities. Each sample starts with a fresh world and runs the following operations in order.

1. Spawn all entities into a preallocated handle buffer. World storage grows normally.
2. Outside timing, insert Position(index) and Velocity(3) on every entity and Marker(7) on every hundredth entity starting at zero.
3. Sum component values and count matches for Position/Velocity, Position/Marker and Marker/Position. Each query includes its checksum computation.
4. Add three to every Position in one mutable traversal.
5. Despawn all entities in creation order with all three component types registered.

Each timer covers one complete batch. Checks outside timing verify handle validity, counts, checksums, exact updated positions, removal and empty columns. Release assertions remain enabled. The CSV gives median and nearest-rank p95 (30th ordered sample) in nanoseconds per batch. These are isolated ECS operations, not game frame times. Do not set machine-dependent test thresholds.

## Codex Cloud 0.0.3

Debian 13, Linux 6.18.64 x86_64, Intel Xeon Platinum 8573C reported by the guest, three available CPUs. Rust and Cargo 1.101.0 stable, release profile with thin LTO. No CPU pinning. Measurements were taken offline with DISPLAY and WAYLAND_DISPLAY unset.

[CSV summaries](benchmarks/) compare a332599 (baseline) with 75dacf3 (smaller-column lookup and equal-length merge). Unsuffixed files are run 1. Runs 2 and 3 alternate baseline and modified binaries. The table reports the median of the three run medians in microseconds per batch.

| Entities | Workload | Baseline µs | Modified µs |
| ---: | --- | ---: | ---: |
| 1000 | spawn | 3.848 | 3.826 |
| 1000 | dense_pair | 51.013 | 8.745 |
| 1000 | sparse_second | 15.846 | 0.546 |
| 1000 | sparse_first | 0.586 | 0.495 |
| 1000 | update | 3.595 | 3.489 |
| 1000 | despawn | 69.948 | 67.773 |
| 10000 | spawn | 98.907 | 101.421 |
| 10000 | dense_pair | 1270.889 | 104.726 |
| 10000 | sparse_second | 252.716 | 11.069 |
| 10000 | sparse_first | 10.423 | 9.886 |
| 10000 | update | 39.010 | 41.907 |
| 10000 | despawn | 1269.659 | 1285.715 |

The dense and sparse-second queries took less time in all three paired runs at both sizes. Sparse-first already traversed the smaller column. Other workloads varied, including slower update and despawn medians at 10,000. Timing noise and fixed workload order limit attribution. The first runs sampled /proc/PID/status VmHWM approximately every 10 ms, observing 2,832 KiB and 2,768 KiB respectively. These are approximate process high-water marks and do not establish a memory improvement.

Near-equal column sizes still use ordered lookups. Measure intermediate densities and overlap before choosing a crossover. Rendering and the target Intel Core i5-12500/UHD 770 and Ryzen 7 5800X/RTX 3060 Ti machines remain unmeasured.
