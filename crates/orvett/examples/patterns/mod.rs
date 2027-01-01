use orvett::prelude::*;
/// An asymmetric 9×9 checker with a different color at each corner.
pub fn checker() -> Texture {
    let mut pixels = Vec::new();
    for y in 0..9 {
        for x in 0..9 {
            let rgb = match (x, y) {
                (0, 0) => [255, 83, 93],
                (8, 0) => [255, 216, 89],
                (0, 8) => [61, 236, 159],
                (8, 8) => [169, 116, 255],
                _ if (x + y) % 2 == 0 => [40, 173, 209],
                _ => [16, 43, 78],
            };
            pixels.extend(rgb);
            pixels.push(255);
        }
    }
    Texture::rgba(9, 9, pixels).unwrap()
}
