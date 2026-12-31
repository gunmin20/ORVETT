# Performance

No hardware benchmark results are available. The low-end reference is an Intel Core i5-12500 with UHD Graphics 770. The development reference is a Ryzen 7 5800X with an RTX 3060 Ti and 32 GB RAM.

Before changing storage, measure release builds with fixed entity counts, component density and spawn/despawn rates. Record commit, compiler, OS, hardware, warmup, sample count, median and tail tick times and peak memory. Validate the final state across runs. Measure rendering separately when available.

Pair queries traverse the first column and perform ordered lookups in the second. Despawn visits every registered type. Include sparse and dense cases. A fixed-step cap bounds invocations per frame but cannot bound the cost of a system.
