# Roadmap

Versions express intent. No release dates are committed.

| Phase | Scope |
| --- | --- |
| 0 · 0.0.x | Headless foundation in 0.0.1. Frame diagnostics and system errors in 0.0.2. Headless ECS measurements and pair query improvements in 0.0.3. Size-based pair traversal in 0.0.4. Read-only world statistics in 0.0.5. Checked registration in 0.0.6. Tick-indexed headless scenarios in 0.0.7. Headless presentation separation in 0.0.8. Continue platform validation alongside optional window integration. |
| 1 · 0.1–0.3 | Optional single-window host in 0.1.0. Optional wgpu clear pass in 0.1.1. WGSL triangle in 0.1.2. Indexed color meshes in 0.1.3. Orthographic camera and transforms in 0.1.4. Keyboard and pointer input in 0.1.5. sRGB textures in 0.1.6. Interactive sprites in 0.1.7. Atlas animation in 0.1.8, swept collision in 0.1.9 and Orvett Meadow in 0.2.0. Layered maps, typed assets, scene loading, optional audio and measured 2D optimizations in 0.2.1–0.2.5. Next validate project loading and desktop backends. Planned work includes 3D cameras, lighting, materials, physics and a basic editor |
| 2 · 0.4–0.5 | Authoritative dedicated servers, prediction, replication, interpolation, diagnostics and latency tests |
| 3 · 0.6 | Seeded noise, modular generation, wave function collapse, streaming chunks, navigation and validation |
| 4 · 0.7–0.8 | Editor, scripting, animation, UI, plugin packaging, templates and export |
| 5 · 0.9 | Local inspection, MCP, commands, gameplay tests, debugging, profiling, snapshots and experimental world branching |
| 1.0 | Stable API, documentation, benchmarks, platform validation and production examples |

The desktop host uses winit. The renderer uses wgpu and glam. Evaluate Rapier, egui, glTF and Lua when their respective features begin. Preserve a headless build with optional integrations.
