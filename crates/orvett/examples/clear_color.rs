mod common;
use orvett::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    common::show(Scene::clear([0.015, 0.12, 0.45]))
}
