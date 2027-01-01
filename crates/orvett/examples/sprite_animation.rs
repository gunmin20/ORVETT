mod controls;
mod demo;
mod hero;
pub mod showcase;
fn main() -> demo::Result {
    showcase::run(showcase::Mode::Animation)
}
