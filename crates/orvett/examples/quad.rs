mod common;
use orvett::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut scene = Scene::clear([0.005, 0.009, 0.028]);
    scene.meshes.push(Mesh::new(
        vec![
            Vertex::new([-0.45, 0.65], [0.02, 0.96, 0.68]),
            Vertex::new([0.45, 0.65], [0.03, 0.34, 1.]),
            Vertex::new([0.45, -0.65], [0.51, 0.045, 0.94]),
            Vertex::new([-0.45, -0.65], [1., 0.09, 0.28]),
        ],
        vec![0, 1, 2, 0, 2, 3],
    )?);
    common::show(scene)
}
