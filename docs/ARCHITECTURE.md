# Runtime architecture

The examples depend only on the public `orvett::prelude`. The facade re-exports three libraries. Only `orvett-app` depends on both lower layers. Core and ECS are independent.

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

One ordered map per component type stores values keyed by full handle. Queries walk slot order. Pair queries probe the second column for each match in the first. Resources hold one value per type. Rust borrows constrain mutation to one column at a time.

## Future boundaries

Keep display and device state outside simulation. A renderer can consume extracted frame data. Network replay and snapshots will need explicit tick inputs, durable IDs mapped to live handles, versioned component schemas and restore tests. Inspection and optional AI commands should use the same validated boundaries as local tools. No serialization, command transport or snapshot support exists yet.
