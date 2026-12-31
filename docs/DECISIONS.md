# Decisions for 0.0.1

- Use stable Rust and workspace path dependencies. Standard library callbacks provide structured lifecycle events without global subscriber setup. Revisit tracing when spans or filtering are required.
- Use integer durations. Round the tick interval to the nearest nanosecond. The default 60 Hz interval is 16,666,667 ns. Use the clock interval for exact tick batches. A one-second frame need not yield 60 ticks.
- Bound catch-up at eight ticks per frame by default. Drop excess whole ticks and preserve the fractional remainder. This trades wall-time fidelity for bounded work. Use explicit batches when every simulation tick matters.
- Keep type erasure at the column boundary using safe downcasts. Ordered maps make iteration predictable and sparse storage straightforward. Measure workloads before considering dense storage or archetypes.
- Keep scheduling serial. Exclusive access avoids runtime borrow conflicts and makes order observable. Parallel execution would require declared access and ordering rules.
