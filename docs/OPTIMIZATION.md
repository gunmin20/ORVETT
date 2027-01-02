# 2D costs in 0.2.5

[Full measurements](benchmarks/025.csv) list sample count, minimum, median and maximum in nanoseconds for each input. Run from the repository root with stable Rust.

```sh
cargo test --release -p orvett-scene --test scale -- --ignored --nocapture
```

On Linux x86_64, Rust 1.101.0, shared Xeon Platinum 8573C with a two-CPU quota, the release probe used 11 samples. Before is 2b98c10 with the 0.2.0 contact and extraction algorithms. After includes 499415c and the extraction changes in 673b3d7. This measures CPU work only. The host is shared and the ranges overlap for several workloads. Each closure runs once to warm up, except spawn, despawn and unload which use freshly prepared inputs.

| Workload | Before median ms | After median ms |
| --- | ---: | ---: |
| 10k sparse circles | 2.765469 | 2.282552 |
| 10k dense circles | 20.260255 | 8.232413 |
| 10k fixed circles | 4.154816 | 0.020158 |
| 10k full sprite extraction | 1.134388 | 0.628556 |
| 10k sprite viewport extraction | unavailable | 0.576844 |
| 100k component lookups | 13.614737 | 13.462447 |
| 100k component iteration | 0.416311 | 0.403574 |

## What changed

- Contacts keeps the X sweep. At spacing 1.5, 39,402 pairs survived broad-phase pruning for 10k unit circles. Reusing sorted ID vectors avoids rebuilding a tree each tick. Fixed-only worlds skip sorting and still emit outstanding exits. At spacing 4 there were zero candidates. Very dense or vertically aligned layouts can still have quadratic cost.
- ECS storage and query planning stayed unchanged. Short runs vary even for unchanged code. For example the earlier [0.2.0](PERFORMANCE.md) sparse sweep took 2.642 ms. Do not attribute differences between runs solely to code.
- In the same after run, a 960×540 view kept 170 of 10,000 sprites. The single shared image already batches into one draw. Culling saves instance work there. It can merge adjacent runs separated by an invisible texture. A 100-sprite full extraction rose from 4.605 to 4.972 µs. Use full extraction when no viewport is known.
- The tile probe visits one filled 32-unit layer with and without 960×540 bounds. At 512² the medians were 447,380 and 843 ns respectively. Meadow bakes its floor and culls scenery separately.
- GPU bindings share the uploaded view for different filters. Instance buffers grow on demand and update dirty ranges. The GPU test checks upload count and removal after dropping CPU images. It does not measure driver memory or native GPU speed.

## Lifetime and diagnostics

Cold means an empty AssetServer with a potentially warm OS file cache. Cached access reuses a typed handle. Scene load parses gallery JSON in memory, save encodes it, reload parses and switches, and switch times 100 world replacements. Across another 500 switch, unload and collect cycles, cached entries returned to zero each time. Linux VmRSS was 7,812 KiB at both endpoints. Two readings cannot exclude transient peaks or leaks.

Use Clock::delta and tick for supplied frame duration and fixed tick count. For a nonzero wall-clock delta, its reciprocal in seconds estimates host FPS. Injected ticks cannot measure presentation FPS. World::stats reports entities, AssetServer::stats reports entries, and Contacts::candidates reports pairs tested. Scene::stats counts extracted sprites, viewport rejects, distinct image allocations and planned draws including meshes. It allocates a temporary set on request and excludes hidden sprites from both sprite counts.
