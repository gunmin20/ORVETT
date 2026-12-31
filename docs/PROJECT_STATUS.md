# Project status

**0.0.2 · Phase 0 · unreleased**. Public APIs remain experimental. The diagnostics milestone builds on the 0.0.1 headless foundation. Four libraries and three examples run offline with no external crates.

- Core tracks frame time, tick count and fractional carry. FrameDiagnostics reports due, executed, dropped, pending and cancelled steps.
- App owns lifecycle logging, plugins and four serial schedules. Fallible systems return errors through the host after cleanup. Handle the Result from shutdown when migrating from 0.0.1.
- ECS provides world-scoped generational handles, typed component storage, queries and resources. See [Architecture](ARCHITECTURE.md) and [Decisions](DECISIONS.md).

## Validation

Linux x86_64 in Codex Cloud, rustc and Cargo 1.101.0, code revision `4bfc3ea`. All six [Cargo checks](TESTING.md) passed offline with DISPLAY and WAYLAND_DISPLAY unset. All 23 tests passed, including 11 unit tests, 11 integration tests and one doctest. Both README snippets ran in a separate Cargo project.

Hello exited at frame 3 with x = 6. Headless verified 500 ticks and distance 1,500. Diagnostics verified nine due ticks, two executed, five dropped, two cancelled and 25 ms carried forward.

Windows x86_64 and macOS arm64/x86_64 remain unverified. Android and WebAssembly are future targets. No GPU tests or hardware benchmarks were performed.

## Limitations and next work

Intervals round to nanoseconds. Only the current frame's diagnostics are retained. System failures preserve messages but do not undo mutations or catch panics. Entities cannot be persisted across worlds. Scheduling is serial and cross-platform determinism is unverified.

**Recommended 0.0.3 task** — implement a repeatable headless ECS benchmark following [Performance](PERFORMANCE.md). Measure spawn, despawn, sparse and dense queries, and updates on fixed inputs. Verify final state separately from timing and record the environment. Avoid machine-specific timing thresholds in regression tests.

Validate Windows and macOS when hosts are available. Keep window and rendering dependencies optional in Phase 1. See the [roadmap](ROADMAP.md).
