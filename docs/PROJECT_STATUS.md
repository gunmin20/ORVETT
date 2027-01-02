# Project status

**0.2.5 · Phase 1 · unreleased**. Twelve engine libraries and optional graphics examples. The default facade loads CPU content through PNG, glam and JSON without a window, GPU or audio device. A fresh Cargo cache needs [registry preparation](DEVELOPMENT.md) for optional dependency resolution.

- The window feature enables winit 0.30.13 through orvett-window. The desktop host publishes physical size, supplies elapsed time and handles pause, resume and shutdown. The render feature adds wgpu presentation and offscreen readback.
- Static scenes support indexed triangles, linear RGB vertex colors and ordered opaque drawing. The desktop host reuses the pipeline and GPU buffers across redraws and resizes. Offscreen capture supports RGBA readback and PNG export.
- Core tracks frame time, tick count and fractional carry. FrameDiagnostics reports due, executed, dropped, pending and cancelled steps.
- App owns lifecycle logging, plugins and four serial schedules. Fallible systems return errors through the host after cleanup. Checked registration returns RegistrationError after configuration closes. Existing convenience methods still panic on late registration.
- ECS provides world-scoped generational handles, typed component storage, queries and resources. Pair queries merge when the smaller column holds at least 25% as many entries as the larger. Otherwise they scan the smaller column. See [Architecture](ARCHITECTURE.md) and [Decisions](DECISIONS.md).
- WorldStats exposes live entities, registered component types and resource counts. ComponentStats and typed counts support on-demand inspection without reading stored values.
- 0.1.4 — Added Transform2D, Camera2D and aspect-correct ECS mesh rendering. See [2D rendering](RENDERING.md).
- 0.1.5 — Added injectable input, action bindings and interactive_shapes.
- 0.1.6 — Added PNG decoding, sRGB texture sampling, nearest and linear filters and alpha blending.
- 0.1.7 — [Sprite playground](SPRITES.md) combines sorted sprite extraction, shared texture instances, a following camera and [injectable controls](INPUT.md). The demo uses original pixel art and tile terrain generated locally.

- 0.1.8 — [Atlas animation](ANIMATION.md) supports arbitrary rectangles, grid sheets and fixed-tick playback.

- 0.1.9 — [Collision](COLLISION.md) adds sweep events, sensors and kinematic sliding.

- 0.2.0 — [Orvett Meadow](GAMEPLAY.md) adds a 40×28 tile world, idle/walk/run poses, twelve pickups, a gated exit and key-only route replay. See [art sources](ASSETS.md).

- 0.2.1–0.2.5 — [Tile maps](TILEMAP.md), [typed assets](ASSETS.md), [versioned scenes](SCENE.md), [optional sound](AUDIO.md), viewport extraction, contact buffer reuse and [diagnostics](OPTIMIZATION.md). The prelude exports WorldScene for authored files and Scene for rendering.

## Validation

On dev/engine-foundation-0.2.5, based on ed300dd, stable Rust 1.101.0 on Linux x86_64 passed 98 default tests (4 opt-in) and 106 all-feature tests (16 opt-in). Totals overlap. The 0.2.0 checkout passed 89 and 97 respectively. Release probes include 500 scene unload and collection cycles. See the [CSV](benchmarks/025.csv) for timings.

All 16 opt-in cases passed separately, including four camera readbacks and seven renderer tests. Formatting, both target checks, both Clippy configurations with warnings denied, debug and release builds, both documentation builds, Vulkan fallback checks and diff checks passed. Meadow passed four tests with render and five with render and audio. The missing gem09 fixture returned a level error.

Xvfb ran 27 window examples. Injected X11 input moved the character, paused, restarted, resized and closed Meadow. The key-only route collected 12 gems by active tick 881 and won at 1093. All 43 comparable PNGs matched the 0.2.0 reference bytes, including 28 gameplay frames and five start sizes from 960×540 to 3440×1440. The GIF matched the RGB samples of all 28 frames. Mesa 25.0.7 Vulkan lavapipe used the CPU. No physical GPU or speaker, Windows or macOS validation.

### Earlier milestones

0.2.4 passed offline PCM, mixer, completion and Meadow cue checks. Device playback is unverified.

0.2.3 passed live component round-trip, stable link, failed switch and repeated switch checks plus the two gallery captures and Meadow replay.

0.2.2 passed typed asset tests, three asset programs and Meadow replay. Duplicate image requests read one file.

0.2.1 passed two tilemap tests, four graphical examples and the original replay. The initial PNG matched 0.2.0 exactly.

0.2.0 on Linux x86_64, stable Rust 1.101.0, code revision `466a599`. Default workspace tests passed 89 with 3 opt-in cases, all features passed 97 with 14 opt-in cases. These runs overlap. All fourteen opt-in cases passed separately, including the two earlier release ECS probes. Formatting, both target checks, both Clippy configurations with warnings denied, debug and release builds, both rustdoc configurations, Vulkan missing-driver behavior and diff checks passed. See [scale measurements](PERFORMANCE.md). Meadow passed three tests including two identical full playthroughs, pause and restart, and a held sprint against water. A shallow box overlap that allowed tunneling was reproduced and fixed. The regression also checks sliding past a tile seam.

Xvfb ran all 21 window examples. X11 key events moved the player, paused the world, restarted the game and closed the resized window. Mesa 25.0.7 lavapipe (llvmpipe LLVM 19.1.7, Vulkan CPU) produced all captures. The character cap occupied 45×15, 60×20, 90×30, 120×40 and 120×40 pixels at 960×540, 1280×720, 1920×1080, 2560×1440 and 3440×1440. All eleven earlier example PNGs at their default sizes matched the 0.1.7 references byte for byte. The 28 gameplay samples and 16 pose samples matched the RGB pixels of the two exported GIFs.

The route found all twelve gems by active tick 881 and won on tick 1093. A final eight-tick input batch advanced the host to tick 1097. The game clock stays frozen after victory. The example uses an authored tile function and a small fixed bitmap HUD. No general tile editor, persistent save, multiplayer, AI service or full physics solver is included. Validation does not cover hardware GPUs, Windows, macOS or native Wayland.

### Intermediate milestones

0.1.9 passed five collision cases, the release sweep probe, all-feature Clippy and workspace tests, three camera readbacks and three collision example captures.

0.1.8 passed all-feature workspace tests, the three camera adapter cases and offscreen capture of all three new examples.

### 0.1.7 baseline

Linux x86_64, code revision `117f26d`, stable Rust and Cargo 1.101.0. All [required checks](TESTING.md) passed offline including both feature configurations of check, Clippy, tests and rustdoc. Default tests passed 81 with two timing cases skipped. All features passed 89 with eleven opt-in cases skipped. The suites overlap. The skipped cases passed separately, including seven renderer tests, two camera/sprite readback tests and two release ECS timing tests. Three playground tests passed separately. Release scenario tests passed 16. All headless examples, 12 benchmark workloads, 14 Xvfb examples and the missing-driver regression passed.

Mesa 25.0.7 lavapipe on Vulkan (CPU llvmpipe, LLVM 19.1.7) produced the [reference PNG](images/sprite_playground.png). The courier outline measured 57×75, 114×150 and 152×200 at 960×540, 1920×1080 and 3440×1440 respectively. Injecting D for twenty ticks changed 426,423 of 518,400 pixels at 960×540. In a separate Xvfb session, XTest input changed 4,165 of 6,420 sample positions on movement and 4,865 on zoom. A repeated sample at rest matched each frame. R restored the initial samples and Escape exited after resizing to 640×480. Interactive shapes changed 334 samples on movement and 579 on zoom. These interactive counts depend on event timing. See [measurements](PERFORMANCE.md).

### Earlier validation

0.1.6 passed seven adapter tests including unaligned 3×2 UV readback, blending, sampler interpolation and repeated bindings. All three texture examples produced offscreen captures and passed Xvfb smoke runs.

0.1.5 passed keyboard, mouse and interactive shapes Xvfb smoke tests. Synthetic X11 D and wheel inputs changed 337 and 579 sampled pixels respectively. Escape stopped the app after resize.

The 0.1.4 projection regression moves a square eight ticks and checks visible bounds at 960×540, 640×480, 1024×1024 and 3440×1440. All passed within one pixel. Both examples passed Xvfb smoke runs.

0.1.3 used the Vulkan CPU adapter llvmpipe (LLVM 19.1.7, 256 bits), Mesa 25.0.7 lavapipe. All four opt-in GPU tests passed. Two overlapping indexed rectangles were checked across 5,280 pixels plus a background sample. The EGL regression script verified that an unavailable EGL vendor does not prevent Vulkan rendering and that missing drivers return an adapter error with status 1.

All four examples exited at tick 30 in Xvfb. Separate runs verified mapped X11 windows, resized from 960×540 to 640×360, sampled the window via XGetImage and closed via WM_DELETE_WINDOW. Samples at (1,1), (320,180) and (420,240) follow. Links show offscreen captures at the original size.

| Example | Upper left | Center | Lower right of center |
| --- | --- | --- | --- |
| [clear_color](images/clear_color.png) | #2161b3 | #2161b3 | #2161b3 |
| [triangle](images/triangle.png) | #10182f | #bf95c4 | #a458e6 |
| [quad](images/quad.png) | #10182f | #8dbce8 | #a87ef4 |
| [multiple_shapes](images/multiple_shapes.png) | #332570 | #7a3e86 | #ac5888 |

0.1.2 passed three GPU tests including invalid WGSL, missing pipeline entry points and interpolated triangle coverage. Xvfb showed distinct background and triangle colors after resize.

0.1.1 passed the offscreen clear test and Xvfb smoke run on Mesa 25.0.7 lavapipe (Vulkan CPU, llvmpipe LLVM 19.1.7). Three X11 pixel samples after resizing to 640×360 were #2161b3.

0.1.3 on Linux x86_64 in Codex Cloud, rustc and Cargo 1.101.0, code revision `c4d790d`. All six [Cargo checks](TESTING.md) passed offline with DISPLAY and WAYLAND_DISPLAY unset. After caching dependencies, 71 default tests and 74 all-feature tests passed in overlapping suites. Clippy and rustdoc also passed with all features. Both opt-in timing tests passed separately in release mode. All 16 scenario package tests also passed in release mode. Pair tests compare 1,024 component membership combinations against direct lookup.

The Xvfb smoke test opened a 960×540 X11 window and exited at tick 3. A separate process verified a mapped window, resized it to 640×360, checked terminal output and sent WM_DELETE_WINDOW. Shutdown ran exactly once. Without display variables the native example returned an event loop error and exit code 1. Native Wayland remains unverified and a compositor may require a presented buffer before showing the window.

Hello exited at frame 3 with x = 6. Headless verified 500 ticks and distance 1,500. Diagnostics verified nine due ticks, two executed, five dropped, two cancelled and 25 ms carried forward. Inspection verified that two entities became one while two registered component types and one resource remained. Registration rejected an Update system at tick 2 and verified the counter reached 5 at tick 5.

The scenario verified all 2,048 positive batch partitions against a twelve-tick reference. The changed fixture first diverged at tick 7. The example is limited to an integer motion model and compares inputs against an embedded baseline.

The presentation example extracted the final two executed positions and interpolated outside the ECS. All twelve checkpoints agreed with an independent baseline under 3, 7, 12 and 48 display frames. The 7-frame schedule dropped five intervals and supplied 500 ms of additional time. This is a single-player headless example with one interval of display latency.

Windows x86_64 and macOS arm64/x86_64 remain unverified. Android and WebAssembly are future targets. The release benchmark verified 12 workload/size combinations. [Cloud measurements](PERFORMANCE.md) include three comparisons of lookup and merge over 54 layouts. No physical GPU or target desktop tests were performed.

## Limitations and next work

Intervals round to nanoseconds. Only the current frame's diagnostics are retained. System failures preserve messages but do not undo mutations or catch panics. Entities cannot be persisted across worlds. Scheduling is serial and cross-platform determinism is unverified.

The query rule is conservative for larger columns at 10–12.5% density. Measurements now cover evenly distributed keys and 36 clustered layouts on one Cloud CPU. At 1% density the faster plan depended on placement. Target desktops remain unverified.

Accepted plugins run synchronously and can still panic. Checked registration guards lifecycle state only. A sequence of registrations does not roll back earlier successes.

Meshes have static geometry and dynamic transforms. Only camera-free scenes stretch with the window. Offscreen capture blocks and recreates the device. Linux rendering requires Vulkan. Surface loss, timeout, OS minimization, device exhaustion and suspend/resume have not been induced on a physical desktop. Unit tests cover zero-size restoration, occlusion, cursor exit with queued wheel and motion events, and camera overflow.

One active camera per scene. Viewport culling covers ECS sprites. Direct quads require caller-side filtering. Input exposes a subset of physical keys. Repeated edges in one stage interval coalesce. The original sprite_playground has decorative items. Meadow adds collection and collision. Fractional zoom can yield uneven pixel widths.

Project files assume trusted local directories. Asset reload is synchronous and dependent descriptors need explicit reloads. Scene capture updates the authored object set and omits game progress. The experimental ffplay pipe may drop audio. Broad-phase collision can still be quadratic.

**Recommended next milestone — 0.2.6.** Make a relocatable sample project with a runtime asset root for all examples, validate dependencies before switching and test dependent atlas reloads. Keep the Meadow route as a regression. The reusable world and asset infrastructure can support a later 3D prototype. Perspective cameras, depth, 3D meshes and materials are still planned.

Validate Windows and macOS when hosts are available. See the [roadmap](ROADMAP.md).
