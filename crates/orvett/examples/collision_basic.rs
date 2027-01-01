mod arena;
mod controls;
mod demo;
fn main() -> demo::Result {
    arena::run(false, false)
}
