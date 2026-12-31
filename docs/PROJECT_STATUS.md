# Project status

**0.0.4 · Phase 0 · unreleased**. Public APIs remain experimental. The pair query milestone builds on the headless foundation and diagnostics. Four libraries and four examples run offline with no external crates.

- Core tracks frame time, tick count and fractional carry. FrameDiagnostics reports due, executed, dropped, pending and cancelled steps.
- App owns lifecycle logging, plugins and four serial schedules. Fallible systems return errors through the host after cleanup. Handle the Result from shutdown when migrating from 0.0.1.
- ECS provides world-scoped generational handles, typed component storage, queries and resources. Pair queries merge when the smaller column holds at least 25% as many entries as the larger. Otherwise they scan the smaller column. See [Architecture](ARCHITECTURE.md) and [Decisions](DECISIONS.md).

## Validation

Linux x86_64 in Codex Cloud, rustc and Cargo 1.101.0, code revision `9c0ffcc`. All six [Cargo checks](TESTING.md) passed offline with DISPLAY and WAYLAND_DISPLAY unset. All 31 ordinary tests passed, including 15 unit tests, 15 integration tests and one doctest. The opt-in timing test passed separately in release mode. Pair tests compare 1,024 component membership combinations against direct lookup.

Hello exited at frame 3 with x = 6. Headless verified 500 ticks and distance 1,500. Diagnostics verified nine due ticks, two executed, five dropped, two cancelled and 25 ms carried forward.

Windows x86_64 and macOS arm64/x86_64 remain unverified. Android and WebAssembly are future targets. The release benchmark verified 12 workload/size combinations. [Cloud measurements](PERFORMANCE.md) include three comparisons of lookup and merge over 54 layouts. No GPU or target desktop tests were performed.

## Limitations and next work

Intervals round to nanoseconds. Only the current frame's diagnostics are retained. System failures preserve messages but do not undo mutations or catch panics. Entities cannot be persisted across worlds. Scheduling is serial and cross-platform determinism is unverified.

The query rule is conservative for larger columns at 10–12.5% density. Measurements cover evenly distributed keys on one Cloud CPU. Clustered inputs and target desktops remain unverified.

**Recommended 0.0.5 task** — add read-only headless world statistics for live entities, registered component types, per-type counts and resources. Test updates after replacement, removal, despawn, slot reuse and independent worlds. Keep inspection local and avoid collecting component values or logging each frame.

Validate Windows and macOS when hosts are available. Keep window and rendering dependencies optional in Phase 1. See the [roadmap](ROADMAP.md).
