//! A sunset assembled from indexed strips, a triangle fan and reflections.
mod common;
use orvett::prelude::*;
type Rgb = [f32; 3];

// Join each pair of points on the skyline to a common baseline.
fn strip(points: &[[f32; 2]], base: f32, top: Rgb, bottom: Rgb) -> Result<Mesh, MeshError> {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    for &[x, y] in points {
        let n = vertices.len() as u32;
        vertices.push(Vertex::new([x, y], top));
        vertices.push(Vertex::new([x, base], bottom));
        if n > 0 {
            indices.extend([n - 2, n - 1, n, n, n - 1, n + 1]);
        }
    }
    Mesh::new(vertices, indices)
}

fn sun() -> Result<Mesh, MeshError> {
    let mut vertices = vec![Vertex::new([0.18, 0.19], [1., 0.64, 0.22])];
    let mut indices = Vec::new();
    for i in 0..64 {
        let (y, x) = (i as f32 * std::f32::consts::TAU / 64.).sin_cos();
        vertices.push(Vertex::new(
            [0.18 + x * 0.18, 0.19 + y * 0.32],
            [1., 0.64 + y * 0.32, 0.22 + y * 0.21],
        ));
        indices.extend([0, i + 1, (i + 1) % 64 + 1]);
    }
    Mesh::new(vertices, indices)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut scene = Scene::clear([0.; 3]);
    let layers = &mut scene.meshes;
    let dusk = [0.46, 0.07, 0.32];
    let horizon = [1., 0.29, 0.10];
    let night = [0.004, 0.008, 0.046];
    layers.push(strip(
        &[[-1., 1.], [1., 1.]],
        0.35,
        [0.027, 0.018, 0.16],
        dusk,
    )?);
    layers.push(strip(&[[-1., 0.35], [1., 0.35]], -0.22, dusk, horizon)?);
    layers.push(sun()?);
    layers.push(strip(
        &[
            [-1., 0.1],
            [-0.56, 0.43],
            [-0.26, 0.07],
            [-0.14, 0.15],
            [0.14, -0.07],
            [0.5, 0.26],
            [0.64, 0.14],
            [0.91, 0.46],
            [1., 0.32],
        ],
        -0.22,
        [0.14, 0.038, 0.24],
        [0.62, 0.12, 0.23],
    )?);
    layers.push(strip(
        &[
            [-1., 0.37],
            [-0.8, 0.24],
            [-0.72, 0.28],
            [-0.29, -0.06],
            [-0.22, -0.02],
            [0.06, -0.18],
            [0.38, -0.06],
            [0.72, 0.22],
            [1., 0.02],
        ],
        -0.22,
        [0.046, 0.02, 0.16],
        [0.2, 0.046, 0.23],
    )?);
    layers.push(strip(
        &[[-1., -0.22], [1., -0.22]],
        -1.,
        [0.48, 0.11, 0.26],
        [0.02, 0.03, 0.16],
    )?);
    for i in 0..16 {
        let t = i as f32 / 16.;
        let y = -0.23 - t * 0.68;
        let x = 0.18 + 0.04 * (i as f32 * 4.).sin();
        let r = 0.14 * (1. - t) + 0.014;
        let light = [1. - 0.6 * t, 0.5 - 0.42 * t, 0.17];
        layers.push(strip(
            &[[x - r, y], [x + r, y]],
            y - 0.022 * (1. - t),
            light,
            light,
        )?);
    }
    for sign in [-1., 1.] {
        layers.push(strip(
            &[
                [sign, 0.06],
                [sign * 0.68, -0.13],
                [sign * 0.51, -0.19],
                [sign * 0.39, -0.25],
            ],
            -0.25,
            night,
            [0.037, 0.021, 0.12],
        )?);
        layers.push(strip(
            &[
                [sign, -0.51],
                [sign * 0.72, -0.78],
                [sign * 0.48, -0.86],
                [sign * 0.29, -1.],
            ],
            -1.,
            night,
            night,
        )?);
    }
    common::show(scene)
}
