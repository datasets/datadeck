//! Small chart thumbnails, cropped from the top left (GPUI has no object-position)
//! and decoded off the main thread, so a 1200 px promo PNG is never decoded in render.

use image::{ImageFormat, ImageReader, Limits};
use std::io::Cursor;
use std::path::Path;

/// A thumbnail size in pixels. Request twice the drawn size for Retina screens.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ThumbSize {
    pub width: u32,
    pub height: u32,
}

/// Mine rows draw charts at 40 × 26.
pub const ROW_THUMB: ThumbSize = ThumbSize {
    width: 80,
    height: 52,
};

/// Reads an image file and returns a PNG of exactly `size`, cut from its top left.
pub fn load(path: &Path, size: ThumbSize) -> Option<Vec<u8>> {
    crop_top_left(&std::fs::read(path).ok()?, size)
}

/// Scales the image to cover `size` and keeps the top-left corner, like CSS
/// `object-fit: cover; object-position: top left`.
pub fn crop_top_left(bytes: &[u8], size: ThumbSize) -> Option<Vec<u8>> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(256 * 1024 * 1024);
    reader.limits(limits);
    let image = reader.decode().ok()?;
    let (width, height) = covered_region(image.width(), image.height(), size);
    let mut png = Cursor::new(Vec::new());
    image
        .crop_imm(0, 0, width, height)
        .thumbnail_exact(size.width, size.height)
        .to_rgba8()
        .write_to(&mut png, ImageFormat::Png)
        .ok()?;
    Some(png.into_inner())
}

/// The largest top-left region of a `width` × `height` image with the aspect of `size`.
fn covered_region(width: u32, height: u32, size: ThumbSize) -> (u32, u32) {
    let (w, h, tw, th) = (
        u64::from(width),
        u64::from(height),
        u64::from(size.width),
        u64::from(size.height),
    );
    if w * th > h * tw {
        (((h * tw) / th).max(1) as u32, height)
    } else {
        (width, ((w * th) / tw).max(1) as u32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regions_keep_the_aspect_from_the_top_left() {
        assert_eq!(covered_region(1200, 912, ROW_THUMB), (1200, 780));
        assert_eq!(covered_region(720, 200, ROW_THUMB), (307, 200));
    }

    #[test]
    fn thumbnails_come_out_at_the_requested_size() {
        let mut source = Cursor::new(Vec::new());
        image::RgbImage::new(300, 100)
            .write_to(&mut source, ImageFormat::Png)
            .unwrap();
        let png = crop_top_left(source.get_ref(), ROW_THUMB).unwrap();
        let out = image::load_from_memory(&png).unwrap();
        assert_eq!((out.width(), out.height()), (80, 52));
        assert!(crop_top_left(b"not an image", ROW_THUMB).is_none());
    }
}
