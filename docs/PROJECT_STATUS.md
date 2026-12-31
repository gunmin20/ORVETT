# Project status

**0.0.3 · Phase 0 · unreleased**. Public APIs remain experimental. The ECS measurement milestone builds on the headless foundation and diagnostics. Four libraries and four examples run offline with no external crates.

- Core tracks frame time, tick count and fractional carry. FrameDiagnostics reports due, executed, dropped, pending and cancelled steps.
- App owns lifecycle logging, plugins and four serial schedules. Fallible systems return errors through the host after cleanup. Handle the Result from shutdown when migrating from 0.0.1.
- ECS provides world-scoped generational handles, typed component storage, queries and resources. Pair queries now choose between smaller-column scans and ordered merges. See [Architecture](ARCHITECTURE.md) and [Decisions](DECISIONS.md).

## Validation

Linux x86_64 in Codex Cloud, rustc and Cargo 1.101.0, code revision `b6e4cd6`. All six [Cargo checks](TESTING.md) passed offline with DISPLAY and WAYLAND_DISPLAY unset. All 29 tests passed, including 13 unit tests, 15 integration tests and one doctest. Pair tests compare 1,024 component membership combinations against direct lookup.

Hello exited at frame 3 with x = 6. Headless verified 500 ticks and distance 1,500. Diagnostics verified nine due ticks, two executed, five dropped, two cancelled and 25 ms carried forward.

Windows x86_64 and macOS arm64/x86_64 remain unverified. Android and WebAssembly are future targets. The release benchmark verified 12 workload/size combinations. [Cloud measurements](PERFORMANCE.md) include three runs per revision. No GPU or target desktop tests were performed.

## Limitations and next work

Intervals round to nanoseconds. Only the current frame's diagnostics are retained. System failures preserve messages but do not undo mutations or catch panics. Entities cannot be persisted across worlds. Scheduling is serial and cross-platform determinism is unverified.

**Recommended 0.0.4 task** — extend the benchmark to near-equal sizes and varied overlap, including disjoint columns and a one-entity size difference. Compare the current lookup and merge strategies before broadening the merge condition. Retain ordered results and validate against direct lookup.

Validate Windows and macOS when hosts are available. Keep window and rendering dependencies optional in Phase 1. See the [roadmap](ROADMAP.md).
