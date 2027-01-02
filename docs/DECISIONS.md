# Decisions for 0.0.1

- Use stable Rust and workspace path dependencies. Standard library callbacks provide structured lifecycle events without global subscriber setup. Revisit tracing when spans or filtering are required.
- Use integer durations. Round the tick interval to the nearest nanosecond. The default 60 Hz interval is 16,666,667 ns. Use the clock interval for exact tick batches. A one-second frame need not yield 60 ticks.
- Bound catch-up at eight ticks per frame by default. Drop excess whole ticks and preserve the fractional remainder. This trades wall-time fidelity for bounded work. Use explicit batches when every simulation tick matters.
- Keep type erasure at the column boundary using safe downcasts. Ordered maps make iteration predictable and sparse storage straightforward. Measure workloads before considering dense storage or archetypes.
- Keep scheduling serial. Exclusive access avoids runtime borrow conflicts and makes order observable. Parallel execution would require declared access and ordering rules.

## 0.0.2

- Use u128 for due and dropped counts since a nanosecond interval with Duration::MAX exceeds u64. Admitted work fits the u32 configuration limit. Preserve the existing interval rounding and fractional carry.
- Keep a single snapshot on the clock to bound memory and avoid per-frame logging. Application hosts can decide which samples to retain.
- Preserve errors raised during cleanup along with the triggering error. Store Display text on failure so systems can use different error types. Original error types and source chains are not retained.

## 0.0.3

- Use the public prelude and standard library timing for a standalone benchmark. Keep correctness assertions outside timers and timing thresholds out of tests.
- Select pair traversal from map lengths. When sizes differ, scan the smaller column and probe the other. Equal sizes permit a linear ordered merge without assuming identical membership. Retain the existing ordered storage and avoid choosing an unmeasured density threshold. See [measurements](PERFORMANCE.md).

## 0.0.4

- Merge if the smaller column contains at least one quarter of the larger column's entries. Use ceiling division to avoid overflow. All sampled layouts at or above this ratio favored merge at both sizes. Below it, retain lookup because the crossover varied with size. This is a heuristic for the current ordered storage.
- Select from lengths in constant time. Measuring overlap before each query would perform much of the work twice. Keep forced plans private and exercise the production iterators through an opt-in release test.

## 0.0.5

- Maintain one live entity counter per world. Subtracting the free-list length from slot capacity would count retired slots. Update the counter only on successful creation and destruction.
- Read resource and column lengths from storage to avoid duplicate counters on insertion, replacement and removal. Overall totals take constant time and a typed count takes one hash lookup. Metadata enumeration visits the component registry and reads column lengths without scanning entities. No inspection API allocates or requires Clone, Debug or serialization on stored types.
- Keep presentation sorting in the caller. Metadata is local and opt-in, and the existing application world accessor works before, during and after simulation.

## 0.0.6

- Keep RegistrationError in the application layer and re-export it through the prelude. Hosts can match state and stage without parsing text. Existing EngineError matches and runtime failure handling stay unchanged.
- Route convenience methods through the checked methods, retaining the existing panic contract for incorrect registration timing. Check lifecycle before installing anything. Registration validates timing only and does not offer transactional plugin execution.

## 0.0.7

- Keep replay logic local to the scenario example. A single integer motion model provides insufficient evidence for a general serialization or replay API.
- Restrict input to twelve signed 32-bit impulses. Signed 64-bit state accommodates even twelve extreme impulses and their accumulated displacement. Record every tick so temporary divergence is visible even if the final states agree.
- Validate the input file before registration. This prevents malformed input from leaving a partially configured example while preserving the existing nontransactional plugin contract.

## 0.0.8

- Keep integer durations authoritative. Convert nanoseconds to f64 only on request for the display weight. Both numerator and denominator fit exactly because the interval is at most one second.
- Accept one fixed interval of presentation latency to interpolate using known positions. Avoid predicting future input. The example never writes display coordinates to the simulation.
- Reuse the existing scenario fixture and default command. Defer a general render API until there is a real backend. The example assumes a single player and a single-threaded host.

## 0.1.0

- Isolate winit 0.30 behind an opt-in feature. Keep event timing and lifecycle logic testable with supplied timestamps. Normal unit tests never initialize the OS event loop.
- Borrow the app so a rejected host request leaves the world and running simulation accessible. Store client dimensions in physical pixels for a future surface configuration.
- Use WaitUntil for paced updates independently of redraw. A future renderer will need redraw events and presentation timing. No graphics API is required for the current host.

## 0.1.1

- Keep winit in the host and wgpu behind orvett-render/gpu. Use safe owned surface handles, downlevel limits and no optional device features. Synchronous device creation and blocking readback are desktop diagnostics choices. Only the window path retains the device across frames.

## 0.1.2 and 0.1.3

- Replace the first vertex-index triangle shader with a single vertex layout and pipeline for all colored meshes. Keep the original triangle pixel tests. Use safe bytemuck casts on a padding-free C layout.
- Use Vulkan, DX12 and Metal. With no EGL vendor installed, wgpu-hal 24 could panic during eager GL initialization before selecting a Vulkan adapter. Linux requires a Vulkan driver even for capture. The software path uses Mesa lavapipe.
- Prefer persistent immutable buffers until a real use case needs streaming. Clip-space coordinates currently stretch with the surface. Keep world transforms and camera extraction separate from the ECS scheduler.

## 0.1.4–0.1.6

- Use glam for transform composition. Keep original camera-free projection behavior for existing scenes. Extract poses at redraw time without modifying tick order.
- Keep simulated input independent of winit. Consume transitions separately after fixed and frame stages so that a zero-tick frame cannot lose a tap.
- Use a shared unit quad, per-instance transforms and ordered batches. Group only adjacent draws to preserve alpha ordering. Decode PNG locally without external assets.

## 0.1.7

- Keep sprite ownership in the existing World. Extract into a reusable render list keyed by layer and entity. Draw order takes precedence over texture grouping.
- Track image identity with weak references. Let GPU bind groups own views and samplers until no live handle references the pixels. Reuse instance storage, updating from the first changed instance to the last.
- The demo uses hand-authored pixel rows and deterministic terrain generated in Rust. Camera tracking rounds to world units and the courier uses a texel-boundary pivot to align its odd-sized bitmap with physical pixels at the reference resolution.

## 0.1.8 and 0.1.9

Store atlas rectangles on texture views to preserve Sprite literals and share image bindings. Keep animation progression in simulation ticks. Use glam in the headless collision library to share vectors without a renderer. A sorted X sweep avoids spatial hash cell tuning and handles large scenery without multi-cell insertion. Revisit indexing if moving-body scans dominate gameplay.

## 0.2.0

Keep the map generator, HUD, collectibles and routing in the example. Triggers report swept pickup IDs so a fast crossing still collects an item. Gate victory requires an endpoint overlap after the last pickup. Use a separate game tick for pause and victory so the host can continue handling input and resize events.

## 0.2.1–0.2.4

- JSON is shared by maps, atlas descriptors and scenes. Bounds checks precede rectangular storage allocation. Persistent links use object keys and a two-pass rebuild.
- The default facade now includes CPU-only texture and map types. The GPU backend still requires render. Cache keys include both asset type and relative path. See [asset ownership](ASSETS.md).
- Evaluated rodio and CPAL for native playback. Their Linux device builds normally need ALSA development files, unavailable in this environment. Use hound (Apache-2.0) for WAV, a safe Rust mixer and an optional external ffplay sink. FFmpeg is not bundled or required for offline processing. Native playback remains planned.

## 0.2.5 — Keep the sweep and cull during extraction

Measurements support retaining contact vectors and skipping fixed-only sorts. Replacing the broad phase would require evidence across more layouts. View culling happens before cloning, keeps painter order and leaves simulation untouched. Share GPU image views across sampling modes while keeping separate sampler bindings. See [measurements](OPTIMIZATION.md).
