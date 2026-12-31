# Project status

**0.0.7 · Phase 0 · unreleased**. Public APIs remain experimental. The scenario milestone builds on the headless foundation and diagnostics. Four libraries and seven examples run offline with no external crates.

- Core tracks frame time, tick count and fractional carry. FrameDiagnostics reports due, executed, dropped, pending and cancelled steps.
- App owns lifecycle logging, plugins and four serial schedules. Fallible systems return errors through the host after cleanup. Checked registration returns RegistrationError after configuration closes. Existing convenience methods still panic on late registration.
- ECS provides world-scoped generational handles, typed component storage, queries and resources. Pair queries merge when the smaller column holds at least 25% as many entries as the larger. Otherwise they scan the smaller column. See [Architecture](ARCHITECTURE.md) and [Decisions](DECISIONS.md).
- WorldStats exposes live entities, registered component types and resource counts. ComponentStats and typed counts support on-demand inspection without reading stored values.

## Validation

Linux x86_64 in Codex Cloud, rustc and Cargo 1.101.0, code revision `ca1107d`. All six [Cargo checks](TESTING.md) passed offline with DISPLAY and WAYLAND_DISPLAY unset. All 56 ordinary tests passed, including 22 unit tests, 33 integration tests and one doctest. Both opt-in timing tests passed separately in release mode. Pair tests compare 1,024 component membership combinations against direct lookup.

Hello exited at frame 3 with x = 6. Headless verified 500 ticks and distance 1,500. Diagnostics verified nine due ticks, two executed, five dropped, two cancelled and 25 ms carried forward. Inspection verified that two entities became one while two registered component types and one resource remained. Registration rejected an Update system at tick 2 and verified the counter reached 5 at tick 5.

The scenario verified all 2,048 positive batch partitions against a twelve-tick reference. The changed fixture first diverged at tick 7. All nine scenario tests also passed in release mode. The example is limited to an integer motion model and compares inputs against an embedded baseline.

Windows x86_64 and macOS arm64/x86_64 remain unverified. Android and WebAssembly are future targets. The release benchmark verified 12 workload/size combinations. [Cloud measurements](PERFORMANCE.md) include three comparisons of lookup and merge over 54 layouts. No GPU or target desktop tests were performed.

## Limitations and next work

Intervals round to nanoseconds. Only the current frame's diagnostics are retained. System failures preserve messages but do not undo mutations or catch panics. Entities cannot be persisted across worlds. Scheduling is serial and cross-platform determinism is unverified.

The query rule is conservative for larger columns at 10–12.5% density. Measurements now cover evenly distributed keys and 36 clustered layouts on one Cloud CPU. At 1% density the faster plan depended on placement. Target desktops remain unverified.

Accepted plugins run synchronously and can still panic. Checked registration guards lifecycle state only. A sequence of registrations does not roll back earlier successes.

**Recommended 0.0.8 task** — validate the separation of simulation and presentation before optional rendering. Use a headless example to extract previous and current positions after fixed ticks, interpolate only for display using the fractional remainder and verify that different display frame schedules leave simulation checkpoints intact. Cover zero-tick frames, multiple ticks and capped catch-up.

Validate Windows and macOS when hosts are available. Keep window and rendering dependencies optional in Phase 1. See the [roadmap](ROADMAP.md).
