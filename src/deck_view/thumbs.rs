//! Chart thumbnails decoded off the main thread, so a 1200 px promo PNG is never
//! decoded in render. Row thumbnails are cropped from the top left (GPUI has no
//! object-position); Wall, Post and Triage images are scaled to fit, uncropped.

use image::{ImageFormat, ImageReader, Limits};
use std::io::Cursor;
use std::path::Path;

/// A thumbnail size in pixels. Request twice the drawn size for Retina screens.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ThumbSize {
    pub width: u32,
    pub height: u32,
    pub fit: Fit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Fit {
    /// Exactly the size, cut from the top left (`object-fit: cover`).
    CropTopLeft,
    /// The whole image scaled down to fit inside the size (`object-fit: contain`),
    /// never scaled up.
    Contain,
}

/// Mine rows draw charts at 40 × 26.
pub const ROW_THUMB: ThumbSize = ThumbSize {
    width: 80,
    height: 52,
    fit: Fit::CropTopLeft,
};

/// Wall cells draw charts up to 152 px high (cells widen with the window).
pub const WALL_THUMB: ThumbSize = ThumbSize {
    width: 960,
    height: 304,
    fit: Fit::Contain,
};

/// The Post panel draws its chart about 224 px high in a 420 px column.
pub const POST_THUMB: ThumbSize = ThumbSize {
    width: 740,
    height: 460,
    fit: Fit::Contain,
};

/// Triage's chart column: 652 × about 560 px.
pub const TRIAGE_THUMB: ThumbSize = ThumbSize {
    width: 1304,
    height: 1200,
    fit: Fit::Contain,
};

/// Next-up thumbnails, 44 × 32.
pub const NEXT_THUMB: ThumbSize = ThumbSize {
    width: 88,
    height: 64,
    fit: Fit::CropTopLeft,
};

/// The file's modification time, so a cached thumbnail can tell it is stale.
pub fn modified(path: &Path) -> Option<std::time::SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

/// Reads an image file and returns a PNG made to `size`.
pub fn load(path: &Path, size: ThumbSize) -> Option<Vec<u8>> {
    let bytes = std::fs::read(path).ok()?;
    match size.fit {
        Fit::CropTopLeft => crop_top_left(&bytes, size),
        Fit::Contain => contain(&bytes, size),
    }
}

fn decode(bytes: &[u8]) -> Option<image::DynamicImage> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(256 * 1024 * 1024);
    reader.limits(limits);
    reader.decode().ok()
}

fn encode(image: &image::DynamicImage) -> Option<Vec<u8>> {
    let mut png = Cursor::new(Vec::new());
    image.to_rgba8().write_to(&mut png, ImageFormat::Png).ok()?;
    Some(png.into_inner())
}

/// Scales the whole image down to fit inside `size`, keeping its aspect.
pub fn contain(bytes: &[u8], size: ThumbSize) -> Option<Vec<u8>> {
    let image = decode(bytes)?;
    if image.width() <= size.width && image.height() <= size.height {
        return encode(&image);
    }
    encode(&image.resize(
        size.width,
        size.height,
        image::imageops::FilterType::Triangle,
    ))
}

/// Width and height from a PNG's header, without decoding it.
pub fn png_size(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 24 || &bytes[..8] != b"\x89PNG\r\n\x1a\n" || &bytes[12..16] != b"IHDR" {
        return None;
    }
    let be =
        |at: usize| u32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
    Some((be(16), be(20)))
}

/// The size at which an image of `image` pixels is drawn to fill `bounds` without
/// cropping (contain), so a border can hug it.
pub fn fit_inside(image: (u32, u32), bounds: (f32, f32)) -> (f32, f32) {
    let (w, h) = (image.0.max(1) as f32, image.1.max(1) as f32);
    let ratio = (bounds.0 / w).min(bounds.1 / h);
    (w * ratio, h * ratio)
}

/// Scales the image to cover `size` and keeps the top-left corner, like CSS
/// `object-fit: cover; object-position: top left`.
pub fn crop_top_left(bytes: &[u8], size: ThumbSize) -> Option<Vec<u8>> {
    let image = decode(bytes)?;
    let (width, height) = covered_region(image.width(), image.height(), size);
    encode(
        &image
            .crop_imm(0, 0, width, height)
            .thumbnail_exact(size.width, size.height),
    )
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

    #[test]
    fn contained_images_keep_their_aspect_and_never_grow() {
        let mut source = Cursor::new(Vec::new());
        image::RgbImage::new(1200, 912)
            .write_to(&mut source, ImageFormat::Png)
            .unwrap();
        let png = contain(source.get_ref(), WALL_THUMB).unwrap();
        assert_eq!(png_size(&png), Some((400, 304)));
        let small = contain(&png, WALL_THUMB).unwrap();
        assert_eq!(png_size(&small), Some((400, 304)));
        assert_eq!(png_size(b"not a png"), None);
        assert_eq!(fit_inside((400, 304), (236., 152.)), (200., 152.));
        assert_eq!(fit_inside((192, 128), (236., 152.)), (228., 152.));
    }
}
