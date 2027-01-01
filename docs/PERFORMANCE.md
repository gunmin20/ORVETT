# Performance measurements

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

In 0.0.3 near-equal column sizes used ordered lookups. See below for the follow-up. Rendering and the target Intel Core i5-12500/UHD 770 and Ryzen 7 5800X/RTX 3060 Ti machines remain unmeasured.

## Pair traversal comparison in 0.0.4

At revision `1f8758a`, before changing selection, the [release test](TESTING.md) timed both production iterators on the same prebuilt maps. The host was Linux 6.18.64 x86_64 in Codex Cloud, Xeon Platinum 8573C, three available CPUs, Rust and Cargo 1.101.0. The test alternates which plan runs first, with five warmups and 31 samples per plan per layout. CSV files from [run 1](benchmarks/pairs-1.csv), [run 2](benchmarks/pairs-2.csv) and [run 3](benchmarks/pairs-3.csv) report median and nearest-rank p95 in ns.

The larger column has 1,000 or 10,000 entries. Smaller sizes cover 1%, 5%, 10%, 12.5%, 25%, 50%, 75%, one entry short and equality. Evenly spaced smaller keys share zero, half (rounded down) or all of their entries with the larger column. Unshared keys occupy separate interleaved slots. The timed region includes traversal and checksum, excluding fixture construction, type lookup, plan selection and correctness checks. Each layout verifies the exact ordered tuples against direct lookup before timing. These figures compare strategies, not end-to-end frame times.

Selected medians of three run medians in microseconds per traversal, rounded to three decimals.

| Large | Small | Shared | Probe | Merge |
| ---: | ---: | ---: | ---: | ---: |
| 1,000 | 125 | 125 | 3.060 | 4.446 |
| 1,000 | 250 | 250 | 6.084 | 5.042 |
| 10,000 | 100 | 100 | 3.524 | 40.468 |
| 10,000 | 1,250 | 1,250 | 69.092 | 43.782 |
| 10,000 | 2,500 | 1,250 | 188.609 | 50.644 |
| 10,000 | 9,999 | 0 | 1,273.376 | 101.433 |
| 10,000 | 9,999 | 4,999 | 1,261.338 | 100.307 |
| 10,000 | 9,999 | 9,999 | 914.116 | 82.450 |

Merge had a lower median in all three runs for each of the 30 layouts at or above 25%. At 10% and 12.5% the winner depended on size. The conservative 25% rule leaves some larger cases on the slower plan. Recheck on other CPUs, smaller worlds and clustered keys before generalizing.

At revision `9c0ffcc`, three separate runs of the full release ecs_bench binary showed process VmHWM values of 2,764, 2,872 and 2,908 KiB, sampled from Linux procfs roughly every 10 ms. This covers the whole benchmark process and cannot isolate iterator memory. Both strategies stream results without materializing an intersection.

## Clustered pair follow-up in 0.0.5

Revision `629472b` repeated the 0.0.4 release comparison on Debian 13, Linux 6.18.64 x86_64, Xeon Platinum 8573C, Rust and Cargo 1.101.0. In each of [three](benchmarks/clustered-1.csv) [independent](benchmarks/clustered-2.csv) [runs](benchmarks/clustered-3.csv), the smaller keys occupy a contiguous group at the start or end of 10,000 larger-column entries. Nonmatches use adjacent extra slots. The same five warmups and 31 samples cover six sizes and three overlaps in both placements.

At 100 shared entries, median probe/merge times across runs were 2.250/0.743 µs at the start and 4.539/35.797 µs at the end. The merge can finish early when it exhausts the smaller stream. At 1,000 and 1,250 smaller entries merge won across both placements here, while earlier 0.0.4 results at a smaller world size favored probing at those ratios. At or above 25% merge won all 18 clustered cases in every run. Retain the current rule pending validation across additional world sizes and CPUs.

## 0.1.7 software rendering and ECS

Code revision `cc84013`, Rust and Cargo 1.101.0, Linux x86_64 Codex Cloud reporting Intel Xeon Platinum 8573C, no concurrent builds during these measurements. Shared host load is uncontrolled. On the [release ECS run](benchmarks/cc84013-ecs.csv) with 10,000 entities the median was 95.501 µs for the dense pair pass and 40.217 µs for update. The CSV contains all 12 workloads, warmup and sample counts and p95.

[Capture measurements](benchmarks/cc84013-capture.csv) use the unoptimized dev example with CARGO_PROFILE_DEV_DEBUG=0 and CARGO_INCREMENTAL=0 on Mesa 25.0.7 lavapipe (Vulkan CPU, llvmpipe LLVM 19.1.7). For each resolution, launch `target/debug/examples/sprite_playground --offscreen /tmp/measured.png WIDTH HEIGHT` once to warm caches and five more times in separate processes. Time process launch through exit with a monotonic clock. Compare file bytes after timing. All captures matched their same-size reference.

| Physical pixels | Median elapsed ms |
| --- | ---: |
| 960×540 | 454.665 |
| 1920×1080 | 660.455 |
| 3440×1440 | 1179.723 |

These times include startup, procedural terrain creation, a simulation tick, device creation, upload, rendering, blocking readback, PNG encoding and file output. They cannot predict frame rate, hardware GPU performance or a speedup from batching.

### Camera and input regression run

At revision `117f26d` on the same Cloud configuration, with builds complete, the [release ECS measurements](benchmarks/117f26d-ecs.csv) gave median times of 106.986 µs for the dense pair pass and 41.109 µs for updating 10,000 entities. The [five-run capture medians](benchmarks/117f26d-capture.csv) were 389.617 ms at 960×540, 676.080 ms at 1920×1080 and 1084.943 ms at 3440×1440. Each PNG matched its original reference byte for byte. The shared host and short sample series limit comparisons between revisions.

## 0.2.0 scale probes

Code revision `466a599`, Rust 1.101.0 on Linux x86_64, shared Cloud Xeon Platinum 8573C, two CPU quota. See [Testing](TESTING.md) for commands. All columns are milliseconds.

| Objects | Sprite extraction CPU | Sprite offscreen | Collider sweep CPU | Collider brute force CPU |
| ---: | ---: | ---: | ---: | ---: |
| 100 | 0.050514 | 69.929 | 0.001391 | 0.012254 |
| 1,000 | 0.572099 | 67.796 | 0.054198 | 2.307593 |
| 10,000 | 15.574100 | 107.368 | 2.641741 | 220.373052 |

Sprites share a 4×4 white texture on a 100-column grid. Extraction uses one warmup and the median of 31 dev runs. The median of three 960×540 render_rgba calls includes device creation, upload and readback with Mesa 25.0.7 Vulkan lavapipe on the CPU. It excludes PNG encoding. Both dev probes used CARGO_PROFILE_DEV_DEBUG=0 and CARGO_INCREMENTAL=0.

Collision uses a separate release build and non-overlapping unit circles four units apart on a 100-column grid. The sweep column measures Contacts::update including ECS extraction and sorting after a warmup, median of eleven runs. The comparison times one all-pairs geometry scan of an already extracted list. It supports pruning on this sparse layout. Crowded scenes, moving-body resolution and physical GPU frame rates cannot be inferred from these probes.

## 0.2.5 release probes

See [optimization notes](OPTIMIZATION.md) and [all ranges and medians](benchmarks/025.csv). The new sprite probe uses release CPU extraction. Keep the earlier dev offscreen measurements separate.
