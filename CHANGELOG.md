# Changelog

## 0.2.5 (unreleased)

- Cull transformed sprites, reuse image uploads across filters, report draw counts and reuse contact storage. Added release probes and pixel regressions.

## 0.2.4 (unreleased)

- Added optional WAV mixing and five synthesized Meadow effects with an experimental ffplay sink.

## 0.2.3 (unreleased)

- Added versioned scene descriptors, registered components, persistent object links and staged world replacement.

## 0.2.2 (unreleased)

- Added typed project assets with explicit reload, collection and payload estimates.

## 0.2.1 (unreleased)

- Added layered JSON tilemaps, visible bounds and dirty regions. Moved Meadow terrain and markers to an editable file.

## 0.2.0 (unreleased)

- Added Orvett Meadow, a 40×28 collection game with twelve pickups, a gated exit, pause, restart and input-only victory replay.
- Fixed shallow initial penetration and tangential movement at box seams.

## 0.1.9 (unreleased)

- Added headless collider queries, swept movement, layers, triggers and three examples.

## 0.1.8 (unreleased)

- Added checked atlas views, fixed-tick animation, sparse GPU uploads and three character examples.

## 0.1.7 (unreleased)

- Added ECS sprite extraction, anchor, flips, visibility, tint and ordered instancing with shared textures.
- Added sprite_playground with original pixel art, normalized controls, camera tracking, reset and headless capture.
- Reclaim unused texture bindings and upload only the changed span of instance data.
- Preserve unconsumed pointer motion and wheel input on cursor exit and avoid jumps on window restoration.
- Reject unrepresentable camera projections and coordinate conversions.

## 0.1.6 (unreleased)

- Added PNG decoding, sRGB texture sampling, nearest and linear filters and alpha blending.

## 0.1.5 (unreleased)

- Added injectable input, action bindings and interactive_shapes.

## 0.1.4 (unreleased)

- Added Transform2D, Camera2D and aspect-correct ECS mesh rendering. See [2D rendering](docs/RENDERING.md).

## 0.1.3 (unreleased)

- Added validated indexed meshes with interleaved position and color, persistent vertex and index buffers and ordered drawing.
- Added quad and multiple_shapes examples, sRGB PNG capture and overlapping geometry checks.
- Limited desktop initialization to Vulkan, DX12 and Metal to avoid an EGL loader panic when drivers are missing.

## 0.1.2 (unreleased)

- Added a WGSL triangle example, a retained color pipeline and recoverable shader and pipeline validation errors.

## 0.1.1 (unreleased)

- Added optional wgpu surface rendering, resize and recovery handling, a clear_color example and offscreen PNG capture.

## 0.1.0 (unreleased)

- Added optional desktop window hosting using winit, elapsed-time stepping and a physical WindowSize resource.
- Added resize, suspend, resume and shutdown tests plus an opt-in window example with automatic exit.

## 0.0.8 (unreleased)

- Added Clock::interpolation_alpha() for display interpolation from fractional time.
- Added a headless presentation binary and tests for zero-tick frames, multi-tick frames, capped catch-up, cancellation and simulation independence across frame schedules.

## 0.0.7 (unreleased)

- Added a headless integer scenario with tick-indexed text inputs, per-tick checkpoints, first-divergence reporting and candidate file comparisons.
- Tested batch boundaries, fractional stepping, early exit and rejected registration. The public engine API is unchanged.

## 0.0.6 (unreleased)

- Added checked registration for plugins, ordinary systems and fallible systems. RegistrationError exposes the lifecycle state and the requested system stage when applicable.
- Preserved the existing convenience methods and added a headless example that continues after a rejected registration.

## 0.0.5 (unreleased)

- Added live entity, component type and resource totals, typed counts and read-only component metadata through the prelude.
- Added a headless inspection example, lifecycle and churn tests, and clustered pair measurements.

## 0.0.4 (unreleased)

- Compare pair traversal strategies on 54 layouts, including disjoint and nearly equal columns.
- Merge sorted columns within a four-to-one size ratio. Preserve the public API, tuple order and ascending entity order.

## 0.0.3 (unreleased)

- Added headless ECS measurements, CSV summaries and correctness checks.
- Improved pair traversal for sparse and equally sized columns while retaining slot order and tuple types.

## 0.0.2 (unreleased)

- Added per-frame fixed-step counts, cancellation tracking and a headless diagnostics example.
- Added fallible systems and ordered failure reports including cleanup failures.
- Breaking changes include a Result from App::shutdown and removal of Copy from EngineError.

## 0.0.1 (unreleased)

- Added a Rust workspace, public prelude and headless application lifecycle with ordered systems, plugins and structured event logging.
- Added bounded fixed-step timing, generational entities, component queries and world-local resources.
- Added runnable movement and simulation examples, regression tests and English and Korean getting-started guides.
