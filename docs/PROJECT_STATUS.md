# Project status

**0.0.1 · Phase 0 · unreleased**. The first headless foundation milestone is implemented. Public APIs remain experimental.

- Four libraries and two runnable examples build offline with stable Rust and no external dependencies.
- The core validates timing configuration and tracks frames, fixed ticks and remainder. The application owns lifecycle logging, plugins and four serial schedules.
- World-scoped generational entities support typed component storage, queries, resource replacement and cleanup. See [Architecture](ARCHITECTURE.md) and [Decisions](DECISIONS.md).

## Validation

Linux x86_64 in Codex Cloud, rustc and Cargo 1.101.0, code revision `7f80b4e`. All six [Cargo checks](TESTING.md) passed with offline mode enabled and DISPLAY and WAYLAND_DISPLAY unset. Fifteen tests passed, including nine unit tests, five integration tests and one doctest. Hello exited at frame 3 with x = 6. Headless verified 500 ticks and distance 1,500. Both README snippets ran in an external Cargo project.

Windows x86_64 and macOS arm64/x86_64 remain unverified. Android and WebAssembly are future targets. No GPU tests or hardware benchmarks were performed.

## Limitations and next work

Intervals round to nanoseconds. Excess whole ticks are discarded silently at the cap. Entities cannot be persisted across worlds. Scheduling is single-threaded and systems cannot report recoverable errors through the scheduler. No cross-platform determinism guarantee exists.

**Recommended 0.0.2 task** — expose per-frame due, executed and dropped tick counts. Test fractional carry, maximum duration, exit during catch-up and uncapped single-tick batches. Distinguish backlog dropped by the cap from work cancelled by shutdown. Keep diagnostics available to headless callers without logging every frame.

Then review fallible systems, platform validation and profiling before adding optional window and rendering support. See the [roadmap](ROADMAP.md).
