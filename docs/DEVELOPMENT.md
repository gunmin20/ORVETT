# Development

Install Git and rustup. Enter the repository and run `rustup show`, `rustc -Vv` and `cargo -V`. If required, run `rustup toolchain install stable --profile minimal --component rustfmt,clippy` while online. The project follows stable and sets no separate minimum compiler version.

Use `cargo check -p orvett-ecs` during storage changes and `cargo test -p orvett` for public API tests. Run `cargo doc --workspace --no-deps` to generate local documentation under `target/doc/orvett/index.html`. See [Testing](TESTING.md) before committing.

To try a game in this workspace, create a binary under `examples/` using the manifest pattern from `hello_orvett`. From a separate Cargo project use a path dependency pointing to `crates/orvett`. No registry publication is required.
