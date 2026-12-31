mod common;
use orvett::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    common::show(Scene::triangle())
}
