# Orvett contributor guidance

Read docs/PROJECT_STATUS.md, docs/ARCHITECTURE.md and docs/DECISIONS.md first. Inspect Git status and preserve user changes. Work on a development or assigned branch. Use focused English Conventional Commits. Keep changes local unless publication is requested. Avoid force pushes, automatic merges and releases.

Use stable Rust, workspace metadata and explicit dependency boundaries. Keep unsafe code forbidden and ordinary builds and tests headless. Introduce dependencies with an implemented use case. Preserve offline operation without paid services, telemetry or mandatory AI. Avoid scheduled or costly CI.

Run the commands in docs/TESTING.md. Add regression cases with explicit input and expected state. Record actual validation and remaining work in docs/PROJECT_STATUS.md. Update both READMEs, architecture notes and the changelog as behavior changes. Separate planned features from verified results.

For changes to movement, map layout or fixed ticks, run the Meadow tests and input-only replay in docs/TESTING.md. Keep gameplay and art in examples. Use engine output for screenshots. Check for unmerged prerequisite branches before choosing a PR base.
