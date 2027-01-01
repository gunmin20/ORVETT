# Runtime architecture

The facade re-exports app, core, ECS, input, collision, tilemap, assets and scene APIs by default. The window feature adds the winit host. The render feature enables GPU rendering and PNG capture. App owns a World and a Clock. Neither core nor ECS depends on a display, GPU or native event library.

## One frame

1. Configure a ready app. Plugins build immediately. Register systems before starting.
2. The first start, step or tick batch enters Running and runs Startup once, even for a zero-length batch.
3. A step counts one frame, records the full supplied delta and adds it to the previous fractional remainder.
4. Run FixedUpdate once per due tick up to the configured limit. Each sees the incremented tick. Use `fixed_delta()` for simulation and `delta()` for frame logic.
5. Run Update once, including frames with zero due ticks.

Systems run serially in registration order with exclusive world access. An exit request completes the current stage and skips remaining steps and updates. Explicit shutdown or a request runs Shutdown once for a running app, then enters Stopped. Stopping a ready app skips all systems. Dropping an app releases resources without invoking systems. Stepping a stopped app returns an error.

`run_ticks(n)` supplies exactly one interval per frame, stopping early on exit. It leaves a running app available for further batches. The caller controls pacing and final shutdown. Lifecycle transitions emit typed records to an app-local callback, defaulting to key-value lines on stderr.

## Storage

Each world owns its slots, free list, components and resources. A process-wide atomic allocates world IDs. Each entity also carries a slot and generation. Despawn removes the entire handle from every column before recycling its slot. Exhausted generations retire permanently.

One ordered map per component type stores values keyed by full handle. Queries walk slot order. Pair queries merge sorted maps when the smaller has at least one quarter as many entries as the larger. Otherwise they iterate the smaller map and probe the larger map. A missing column yields an empty iterator. Both return ascending entity slots and preserve the requested tuple order. Resources hold one value per type. Rust borrows constrain mutation to one column at a time.

## Future boundaries

Keep display and device state outside simulation. A renderer can consume extracted frame data. Network replay and snapshots will need explicit tick inputs, durable IDs mapped to live handles, versioned component schemas and restore tests. Inspection and optional AI commands should use the same validated boundaries as local tools. No serialization, command transport or snapshot support exists yet.

## Frame diagnostics and failures in 0.0.2

`Clock::diagnostics()` copies one frame's counters. The initial snapshot is zero. Startup and a zero-length tick batch do not begin a frame. Each new frame replaces the previous snapshot, including any unconsumed steps when driving Clock directly. Use `cancel_pending()` before taking a final snapshot if a manual host abandons a frame.

At any point, due = executed + dropped + cancelled + pending. The cap determines dropped steps before execution. Executed counts a tick when the clock advances, including a tick whose system fails. Shutdown moves pending steps into cancelled before invoking cleanup. Future frames of a stopped batch never became due. Inspect each Update to collect a history and Shutdown to capture early exits.

A system registered with `add_fallible_system` can return an error. An error takes precedence over a simultaneous exit request and skips remaining normal systems immediately. All shutdown systems still run once. The initiating call returns `EngineError::Systems` containing the initial failure followed by cleanup failures in registration order. Each record has a stage, zero-based index within that stage and message. Explicit shutdown also returns a Result. Repeated shutdown succeeds without replaying errors. The host does not roll back world changes or catch panics.

## Read-only inspection in 0.0.5

`World::stats()` copies three counters into WorldStats. Live entities include empty entities and exclude dead and retired slots. Registered component types include empty columns. Resources count currently stored types, so replacing a resource keeps the count unchanged. A saved summary remains valid after mutation, shutdown or world destruction.

`World::component_count::<T>()` distinguishes an absent type from a registered empty column. `World::component_stats()` borrows the world while iterating registered columns in unspecified order. Each ComponentStats record carries a process-local TypeId, a diagnostic Rust type name and the number of entries. Type names can collide and change across builds. Use TypeId for in-process identity and sort labels only for presentation.

The APIs require only a shared borrow. They neither inspect values nor schedule periodic logging. They expose counts, with no serialization or restore capability.

## Registration boundaries in 0.0.6

| App state | try_add_plugin | try_add_system and try_add_fallible_system |
| --- | --- | --- |
| Ready | Build immediately | Append to the requested stage |
| Running or Stopped | Return RegistrationError::Plugin with state | Return RegistrationError::System with state and stage |

The first start, step or run_ticks call closes registration, including run_ticks(0). Shutdown before startup also closes it. Rejection happens before invoking a builder or storing a callback. The rejected argument is dropped. No lifecycle event is emitted and existing schedules, world and clock stay intact. Earlier successful registrations in a chain remain effective.

Successful registration returns a mutable app reference for chaining. Plugin::build still executes user code synchronously. The registration check cannot catch plugin panics or undo plugin side effects. A fallible system reports errors at execution through EngineError::Systems.

## Headless scenario in 0.0.7

The scenario example uses the public prelude and creates a new App and World for each run. It validates the entire input before creating apps. At each one-based fixed tick a movement system adds the signed input to velocity, then adds velocity to position. Both start at zero. A second fixed system records the tick, position and velocity after movement. The first system requests exit on tick 12. The second still runs because exit completes the current stage.

Comparison uses all 12 ordered checkpoints. It excludes process-local entity handles, frame counts and wall time. Different frame partitions may yield identical tick histories when no ticks are dropped. The example has no world restore or input networking and makes no cross-platform physics guarantee.

## Headless presentation in 0.0.8

The scenario package shares its integer simulation between the original replay binary and a presentation binary. The latter initializes both position samples from the player before stepping. A final FixedUpdate system reads the player after movement and shifts the sample pair once per executed tick. A frame with no fixed updates keeps both positions. A frame with multiple ticks leaves the final two consecutive positions. Exit during the fixed stage still captures the final sample.

A single-threaded host owns the sample pair outside the world and shares it with the extraction callback using Rc and Cell. After stepping, the host copies the pair and computes the display position without a mutable world reference. Each sample is local to this one-player example. The engine adds only the clock weight.

`alpha = remainder / fixed_delta` is in [0, 1). Display position is `previous + (current - previous) * alpha`. An exact boundary selects the previous position, even on the final frame. Whole ticks dropped by the cap or cancelled on exit do not generate samples. Compare simulations at equal executed tick counts because a capped frame can discard elapsed time.

## Desktop host in 0.1.0

The facade's `window` feature enables `orvett-window/native`. The host borrows a ready App until the event loop returns. It rejects an already running or stopped app and zero initial dimensions before creating OS resources. Use the main thread once per process, as required by winit.

On resume the host creates one window and inserts its actual physical inner size as a WindowSize resource before startup. The host owns this resource and overwrites it on resize. A positive resize preserves the last frame timestamp. Suspension or either dimension reaching zero clears the deadline. Resume or restoration starts a new elapsed-time baseline and preserves the simulation's fractional remainder.

The event loop waits for a deadline instead of polling continuously. At the deadline it passes measured monotonic elapsed time to App::step. The target host cadence defaults to 60 Hz, independent of fixed simulation frequency. Normal close or destruction exits the loop and runs shutdown. System exits and failures also end the loop. Idempotent shutdown prevents duplicate cleanup. WindowError reports validation, event loop, creation and engine errors.

The window-only path submits no buffers. The render feature adds run_rendered and orvett-render. The host passes an owned Arc of the window to wgpu and drops the renderer on suspension. Simulation deadlines request redraws. Redraw events only draw. Minimized and zero-sized surfaces skip drawing. Lost or outdated surfaces reconfigure for the next redraw, timeouts skip a frame and other acquisition errors end the run with cleanup. Offscreen capture uses the same GPU pass with an sRGB texture and removes row padding after readback.

## Static geometry in 0.1.3

A Scene owns a linear RGB clear color and an ordered list of immutable meshes. Mesh::new rejects non-finite attributes, incomplete triangle lists and out-of-range indices before upload. Each 20-byte vertex contains two f32 clip-space coordinates and three f32 linear color channels. The vertex shader uses w = 1. The fragment shader outputs the interpolated color. Two triangles can reference four corners through six u32 indices.

The host retains CPU geometry for resume. On initialization the renderer validates WGSL and the target-specific pipeline under separate wgpu error scopes. It uploads one vertex and one index buffer per mesh. Each redraw acquires a texture, creates a view and encoder, clears once and issues indexed draws in insertion order. Later geometry covers earlier geometry. No mesh arrays, GPU buffers or pipelines are rebuilt per frame or on ordinary resize. Resizing changes the viewport aspect ratio. There is no camera or depth buffer yet.

For one-shot capture, render_rgba returns tightly packed top-to-bottom bytes. The facade's capture_png adds sRGB metadata. Both are blocking diagnostics and create a fresh device per call.

## 0.1.4 camera

The host extracts mesh transforms and an optional camera from the existing World at redraw. Each mesh has a persistent model-view-projection uniform. Offscreen captures share the same transform path. See [coordinates and matrix order](RENDERING.md).

## Interactive 2D in 0.1.7

The facade exports platform-independent orvett-input alongside app, core and ECS. Input is an optional world resource. The host converts native events. Cursor exit only invalidates the last position. The window driver uses the previous physical size to detect restoration and discard hidden pointer samples while preserving motion during ordinary resizes. The app selects the fixed or frame changes at stage boundaries, preserving the existing order and number of systems. See [Input](INPUT.md).

The renderer reads ECS state without owning a second world. Scene::extract reuses a draw list of visible Sprite and Transform2D pairs, sorted by order and entity. Textured draws share a camera uniform and unit XY/UV vertices. Per-instance axes encode local rotation and scale, including flips. Texture keys use weak ownership. After the last image handle disappears, the next synchronization removes the binding. Contiguous runs of changed instances are uploaded to the retained instance buffer. See [Sprites](SPRITES.md).

## Simulation through 0.1.9

[Animation](ANIMATION.md) operates on shared texture views and integer tick durations. [Collision](COLLISION.md) reads the same ECS via orvett-collision, independent of winit and wgpu. A game can store Contacts as a resource or in a fixed system closure. Only presentation copies positions to Transform2D.

## Content boundaries in 0.2.5

The CPU renderer data model and JSON tilemap feed the typed asset server. Scene loading uses those assets and collision to construct a fresh ECS World. A successful switch replaces the destination, so install runtime resources after switching. WorldScene identifies authored objects with strings. Scene is the extracted render list. Keep file descriptors free of native handles. The optional audio mixer takes PCM and writes samples. Meadow owns the device bridge.

Scene::extract_view filters sprites by rotated bounds before cloning textures and sorting. The window uses physical dimensions. Offscreen callers must pass matching output dimensions. Scene::extract still extracts everything. See [measured costs](OPTIMIZATION.md).

## Meadow

The application registers one fixed system. It reads the same Input resource for native and scripted play. It publishes State after movement, pickup processing and camera updates. A scene selects the tilemap that supplies scenery and fixed colliders at startup. The replay searches its cells for waypoints, then sends keystrokes to the authoritative simulation. Read [Gameplay](GAMEPLAY.md) for entry points. Rendering consumes the existing world. No scene editor, physics solver or remote agent service is required.
