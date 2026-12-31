# Project status

**0.1.2 · Phase 1 · unreleased**. Six engine libraries and optional graphics examples. The default facade uses only local crates. A fresh Cargo cache needs [registry preparation](DEVELOPMENT.md) for optional dependency resolution.

- The window feature enables winit 0.30.13 through orvett-window. The desktop host publishes physical size, supplies elapsed time and handles pause, resume and shutdown. The render feature adds wgpu presentation and offscreen readback.
- Core tracks frame time, tick count and fractional carry. FrameDiagnostics reports due, executed, dropped, pending and cancelled steps.
- App owns lifecycle logging, plugins and four serial schedules. Fallible systems return errors through the host after cleanup. Checked registration returns RegistrationError after configuration closes. Existing convenience methods still panic on late registration.
- ECS provides world-scoped generational handles, typed component storage, queries and resources. Pair queries merge when the smaller column holds at least 25% as many entries as the larger. Otherwise they scan the smaller column. See [Architecture](ARCHITECTURE.md) and [Decisions](DECISIONS.md).
- WorldStats exposes live entities, registered component types and resource counts. ComponentStats and typed counts support on-demand inspection without reading stored values.

## Validation
0.1.2 passed three GPU tests including invalid WGSL, missing pipeline entry points and interpolated triangle coverage. Xvfb showed distinct background and triangle colors after resize.

0.1.1 passed the offscreen clear test and Xvfb smoke run on Mesa 25.0.7 lavapipe (Vulkan CPU, llvmpipe LLVM 19.1.7). Three X11 pixel samples after resizing to 640×360 were #2161b3.

Linux x86_64 in Codex Cloud, rustc and Cargo 1.101.0, code revision `691c8d7`. All six [Cargo checks](TESTING.md) passed offline with DISPLAY and WAYLAND_DISPLAY unset. After caching dependencies, 69 default tests and 71 all-feature tests passed in overlapping suites. Clippy and rustdoc also passed with all features. Both opt-in timing tests passed separately in release mode. All 16 scenario package tests also passed in release mode. Pair tests compare 1,024 component membership combinations against direct lookup.

The Xvfb smoke test opened a 960×540 X11 window and exited at tick 3. A separate process verified a mapped window, resized it to 640×360, checked terminal output and sent WM_DELETE_WINDOW. Shutdown ran exactly once. Without display variables the native example returned an event loop error and exit code 1. Native Wayland remains unverified and a compositor may require a presented buffer before showing the window.

Hello exited at frame 3 with x = 6. Headless verified 500 ticks and distance 1,500. Diagnostics verified nine due ticks, two executed, five dropped, two cancelled and 25 ms carried forward. Inspection verified that two entities became one while two registered component types and one resource remained. Registration rejected an Update system at tick 2 and verified the counter reached 5 at tick 5.

The scenario verified all 2,048 positive batch partitions against a twelve-tick reference. The changed fixture first diverged at tick 7. The example is limited to an integer motion model and compares inputs against an embedded baseline.

The presentation example extracted the final two executed positions and interpolated outside the ECS. All twelve checkpoints agreed with an independent baseline under 3, 7, 12 and 48 display frames. The 7-frame schedule dropped five intervals and supplied 500 ms of additional time. This is a single-player headless example with one interval of display latency.

Windows x86_64 and macOS arm64/x86_64 remain unverified. Android and WebAssembly are future targets. The release benchmark verified 12 workload/size combinations. [Cloud measurements](PERFORMANCE.md) include three comparisons of lookup and merge over 54 layouts. No physical GPU or target desktop tests were performed.

## Limitations and next work

Intervals round to nanoseconds. Only the current frame's diagnostics are retained. System failures preserve messages but do not undo mutations or catch panics. Entities cannot be persisted across worlds. Scheduling is serial and cross-platform determinism is unverified.

The query rule is conservative for larger columns at 10–12.5% density. Measurements now cover evenly distributed keys and 36 clustered layouts on one Cloud CPU. At 1% density the faster plan depended on placement. Target desktops remain unverified.

Accepted plugins run synchronously and can still panic. Checked registration guards lifecycle state only. A sequence of registrations does not roll back earlier successes.

**Recommended next milestone — 0.1.3.** Support indexed meshes and reusable GPU buffers.

Validate Windows and macOS when hosts are available. See the [roadmap](ROADMAP.md).
