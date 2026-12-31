//! Static colored geometry with an optional GPU backend.

/// Clip-space XY position and linear RGB color.
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C)]
#[cfg_attr(feature = "gpu", derive(bytemuck::Pod, bytemuck::Zeroable))]
pub struct Vertex {
    pub position: [f32; 2],
    pub color: [f32; 3],
}

impl Vertex {
    pub const fn new(position: [f32; 2], color: [f32; 3]) -> Self {
        Self { position, color }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum MeshError {
    InvalidTriangleCount,
    InvalidIndex(u32),
    NonFiniteVertex,
}
impl std::fmt::Display for MeshError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidTriangleCount => {
                f.write_str("expected one or more complete triangles within a u32 draw range")
            }
            Self::InvalidIndex(i) => write!(f, "vertex index {i} is out of bounds"),
            Self::NonFiniteVertex => f.write_str("vertex coordinates and colors must be finite"),
        }
    }
}
impl std::error::Error for MeshError {}

/// An immutable, validated list of indexed triangles.
#[derive(Debug)]
pub struct Mesh {
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
}

impl Mesh {
    pub fn new(vertices: Vec<Vertex>, indices: Vec<u32>) -> Result<Self, MeshError> {
        if indices.is_empty()
            || !indices.len().is_multiple_of(3)
            || indices.len() > u32::MAX as usize
        {
            return Err(MeshError::InvalidTriangleCount);
        }
        if let Some(&bad) = indices.iter().find(|&&i| i as usize >= vertices.len()) {
            return Err(MeshError::InvalidIndex(bad));
        }
        if vertices
            .iter()
            .any(|v| v.position.iter().chain(&v.color).any(|n| !n.is_finite()))
        {
            return Err(MeshError::NonFiniteVertex);
        }
        Ok(Self { vertices, indices })
    }
    pub fn vertices(&self) -> &[Vertex] {
        &self.vertices
    }
    pub fn indices(&self) -> &[u32] {
        &self.indices
    }
}

/// Meshes draw in insertion order. Later triangles cover earlier ones.
#[derive(Debug)]
pub struct Scene {
    /// Linear RGB in the range 0..=1.
    pub background: [f64; 3],
    pub meshes: Vec<Mesh>,
}

impl Scene {
    pub fn clear(background: [f64; 3]) -> Self {
        Self {
            background,
            meshes: Vec::new(),
        }
    }
    pub fn triangle() -> Self {
        let mut scene = Self::clear([0.005, 0.009, 0.028]);
        scene.meshes.push(
            Mesh::new(
                vec![
                    Vertex::new([0., 0.78], [1., 0.09, 0.18]),
                    Vertex::new([-0.48, -0.68], [0.015, 0.93, 0.76]),
                    Vertex::new([0.48, -0.68], [0.19, 0.035, 1.]),
                ],
                vec![0, 1, 2],
            )
            .expect("valid built-in triangle"),
        );
        scene
    }
}

#[cfg(feature = "gpu")]
mod gpu;
#[cfg(feature = "gpu")]
pub use gpu::{RenderError, SurfaceRenderer, render_rgba};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_malformed_geometry() {
        let vertices = vec![Vertex::new([0.; 2], [1.; 3]); 3];
        for ids in [vec![], vec![0, 1], vec![0, 1, 2, 0]] {
            assert_eq!(
                Mesh::new(vertices.clone(), ids).unwrap_err(),
                MeshError::InvalidTriangleCount
            );
        }
        assert_eq!(
            Mesh::new(vertices, vec![0, 1, 3]).unwrap_err(),
            MeshError::InvalidIndex(3)
        );
        assert_eq!(
            Mesh::new(vec![Vertex::new([f32::NAN, 0.], [0.; 3])], vec![0; 3]).unwrap_err(),
            MeshError::NonFiniteVertex
        );
    }
    #[test]
    fn indexed_quad_shares_corners() {
        let mesh = Mesh::new(
            vec![Vertex::new([0.; 2], [1.; 3]); 4],
            vec![0, 1, 2, 0, 2, 3],
        )
        .unwrap();
        assert_eq!(mesh.vertices().len(), 4);
        assert_eq!(mesh.indices(), [0, 1, 2, 0, 2, 3]);
        assert_eq!(size_of::<Vertex>(), 20);
    }
}
