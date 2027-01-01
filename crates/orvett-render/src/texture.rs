use crate::{Transform2D, Vec2};
use std::{io::Cursor, sync::Arc};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Filter {
    #[default]
    Nearest,
    Linear,
}
#[derive(Debug)]
struct Pixels {
    width: u32,
    height: u32,
    data: Vec<u8>,
}
/// Clones share immutable, top-left-first sRGB pixels.
#[derive(Debug, Clone)]
pub struct Texture(Arc<Pixels>, Filter, pub(crate) crate::AtlasRegion);

// Weak ownership lets the renderer discard bindings when an asset is replaced.
#[cfg(feature = "gpu")]
pub(crate) struct TextureKey(std::sync::Weak<Pixels>, Filter);
#[cfg(feature = "gpu")]
impl TextureKey {
    pub fn new(t: &Texture) -> Self {
        Self(Arc::downgrade(&t.0), t.1)
    }
    pub fn live(&self) -> bool {
        self.0.strong_count() != 0
    }
    pub fn matches(&self, t: &Texture) -> bool {
        self.same_image(t) && self.1 == t.1
    }
    pub fn same_image(&self, t: &Texture) -> bool {
        self.0.as_ptr() == Arc::as_ptr(&t.0)
    }
}

#[derive(Debug)]
pub enum TextureError {
    InvalidSize,
    Decode(png::DecodingError),
}
impl std::fmt::Display for TextureError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidSize => f.write_str("invalid texture dimensions or RGBA byte count"),
            Self::Decode(e) => write!(f, "PNG decode failed: {e}"),
        }
    }
}
impl std::error::Error for TextureError {}
impl From<png::DecodingError> for TextureError {
    fn from(e: png::DecodingError) -> Self {
        Self::Decode(e)
    }
}

fn byte_count(w: u32, h: u32) -> Result<usize, TextureError> {
    // Bound the expanded image as well as the decoder's own allocations.
    let size = u64::from(w) * u64::from(h);
    if size == 0 || size > 4096 * 4096 {
        return Err(TextureError::InvalidSize);
    }
    Ok(size as usize * 4)
}
impl Texture {
    pub fn rgba(width: u32, height: u32, data: Vec<u8>) -> Result<Self, TextureError> {
        if byte_count(width, height)? != data.len() {
            return Err(TextureError::InvalidSize);
        }
        Ok(Self(
            Arc::new(Pixels {
                width,
                height,
                data,
            }),
            Filter::Nearest,
            crate::AtlasRegion {
                origin: [0, 0],
                size: [width, height],
            },
        ))
    }
    pub fn png(bytes: &[u8]) -> Result<Self, TextureError> {
        let mut decoder = png::Decoder::new(Cursor::new(bytes));
        decoder.set_transformations(png::Transformations::normalize_to_color8());
        let mut reader = decoder.read_info()?;
        let len = byte_count(reader.info().width, reader.info().height)?;
        let mut buf = vec![0; reader.output_buffer_size()];
        let info = reader.next_frame(&mut buf)?;
        reader.finish()?;
        let mut rgba = Vec::new();
        use png::ColorType::*;
        if info.color_type == Rgba {
            rgba = buf;
        } else {
            rgba.reserve(len);
            for p in buf[..info.buffer_size()].chunks_exact(info.color_type.samples()) {
                rgba.extend(match info.color_type {
                    Rgb => [p[0], p[1], p[2], 255],
                    Grayscale => [p[0], p[0], p[0], 255],
                    GrayscaleAlpha => [p[0], p[0], p[0], p[1]],
                    _ => return Err(TextureError::InvalidSize),
                });
            }
        }
        Self::rgba(info.width, info.height, rgba)
    }
    pub fn size(&self) -> [u32; 2] {
        self.2.size
    }
    pub fn image_size(&self) -> [u32; 2] {
        [self.0.width, self.0.height]
    }
    pub fn pixels(&self) -> &[u8] {
        &self.0.data
    }
    pub fn with_filter(mut self, filter: Filter) -> Self {
        self.1 = filter;
        self
    }
    pub fn filter(&self) -> Filter {
        self.1
    }
    pub fn has_shared_pixels(&self) -> bool {
        Arc::strong_count(&self.0) > 1
    }
    pub fn shares_pixels(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

#[derive(Debug, Clone)]
pub struct TexturedQuad {
    pub texture: Texture,
    pub transform: Transform2D,
    pub size: Vec2,
    /// Linear straight-alpha multiplier.
    pub tint: [f32; 4],
}
impl TexturedQuad {
    pub fn new(texture: Texture, size: Vec2) -> Self {
        Self {
            texture,
            size,
            transform: Transform2D::default(),
            tint: [1.; 4],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_invalid_assets() {
        assert!(Texture::png(b"not a png").is_err());
        for (w, h) in [(0, 2), (1, 1), (u32::MAX, u32::MAX)] {
            assert!(Texture::rgba(w, h, vec![]).is_err());
        }
    }
    #[test]
    fn unaligned_rgb_expands_and_shares() {
        let mut buf = Vec::new();
        let mut encoder = png::Encoder::new(&mut buf, 3, 1);
        encoder.set_color(png::ColorType::Rgb);
        encoder
            .write_header()
            .unwrap()
            .write_image_data(&[1, 2, 3, 4, 5, 6, 7, 8, 9])
            .unwrap();
        let tex = Texture::png(&buf).unwrap();
        assert_eq!(tex.pixels(), [1, 2, 3, 255, 4, 5, 6, 255, 7, 8, 9, 255]);
        assert!(tex.shares_pixels(&tex.clone().with_filter(Filter::Linear)));
        assert!(Texture::png(&buf[..buf.len() / 2]).is_err());
    }
}
