use crate::Texture;

/// Pixel coordinates from the upper left, with exclusive far edges.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AtlasRegion {
    pub origin: [u32; 2],
    pub size: [u32; 2],
}

impl Texture {
    /// Select a rectangle relative to this view without copying pixels.
    pub fn region(&self, region: AtlasRegion) -> Option<Self> {
        let mut view = self.clone();
        for i in 0..2 {
            if region.size[i] == 0 || region.origin[i].checked_add(region.size[i])? > self.size()[i]
            {
                return None;
            }
            view.2.origin[i] += region.origin[i];
        }
        view.2.size = region.size;
        Some(view)
    }
    pub fn uv_rect(&self) -> [f32; 4] {
        let [x, y] = self.2.origin;
        let [w, h] = self.size();
        let [a, b] = self.image_size().map(|v| v as f32);
        [
            x as f32 / a,
            y as f32 / b,
            (x + w) as f32 / a,
            (y + h) as f32 / b,
        ]
    }
}

#[derive(Clone, Debug)]
pub struct TextureAtlas(Vec<Texture>);
impl TextureAtlas {
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn new(image: &Texture, regions: &[AtlasRegion]) -> Option<Self> {
        if regions.is_empty() {
            return None;
        }
        regions
            .iter()
            .map(|&r| image.region(r))
            .collect::<Option<_>>()
            .map(Self)
    }
    pub fn frame(&self, index: usize) -> Option<Texture> {
        self.0.get(index).cloned()
    }
}

/// Row-major grid with symmetric outside margins and inter-cell gaps.
pub struct SpriteSheet {
    image: Texture,
    cell: [u32; 2],
    margin: [u32; 2],
    stride: [u32; 2],
    columns: u32,
    count: u32,
}
impl SpriteSheet {
    pub fn grid(
        image: Texture,
        cell: [u32; 2],
        margin: [u32; 2],
        padding: [u32; 2],
    ) -> Option<Self> {
        let mut stride = [0; 2];
        let mut dims = [0; 2];
        for i in 0..2 {
            if cell[i] == 0 {
                return None;
            }
            stride[i] = cell[i].checked_add(padding[i])?;
            let available = image.size()[i].checked_sub(margin[i].checked_mul(2)?)?;
            dims[i] = 1 + available.checked_sub(cell[i])? / stride[i];
        }
        Some(Self {
            image,
            cell,
            margin,
            stride,
            columns: dims[0],
            count: dims[0] * dims[1],
        })
    }
    pub fn frame_count(&self) -> u32 {
        self.count
    }
    pub fn frame(&self, index: u32) -> Option<Texture> {
        if index >= self.count {
            return None;
        }
        let cell = [index % self.columns, index / self.columns];
        self.image.region(AtlasRegion {
            origin: std::array::from_fn(|i| self.margin[i] + cell[i] * self.stride[i]),
            size: self.cell,
        })
    }
}
#[test]
fn grid_checks_bounds_and_keeps_parent_pixels() {
    let image = Texture::rgba(9, 7, vec![0; 9 * 7 * 4]).unwrap();
    let sheet = SpriteSheet::grid(image.clone(), [3, 2], [1, 1], [1, 1]).unwrap();
    let view = sheet.frame(3).unwrap();
    assert_eq!(view.uv_rect(), [5. / 9., 4. / 7., 8. / 9., 6. / 7.]);
    assert!(view.shares_pixels(&image));
    assert!(sheet.frame(4).is_none());
    assert!(
        image
            .region(AtlasRegion {
                origin: [u32::MAX, 0],
                size: [2, 3]
            })
            .is_none()
    );
    assert!(SpriteSheet::grid(image, [0, 1], [0; 2], [0; 2]).is_none());
}
