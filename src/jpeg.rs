//! JPEG quality helpers and encoding.

use crate::{LivePhotoError, Result};
use image::DynamicImage;
use std::io::Cursor;

/// JPEG quality value in the range `1..=100`.
pub type JpegQuality = u8;

/// Default JPEG quality used by the reference web tool.
pub const DEFAULT_QUALITY: JpegQuality = 92;

/// Validate that `quality` is in `1..=100`.
pub fn validate_quality(quality: u8) -> Result<u8> {
    if (1..=100).contains(&quality) {
        Ok(quality)
    } else {
        Err(LivePhotoError::InvalidQuality(quality))
    }
}

/// Encode a [`DynamicImage`] as JPEG bytes.
pub fn encode_to_jpeg(img: &DynamicImage, quality: u8) -> Result<Vec<u8>> {
    let quality = validate_quality(quality)?;
    let mut output = Cursor::new(Vec::new());
    let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut output, quality);
    img.write_with_encoder(encoder)?;
    Ok(output.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::RgbImage;

    #[test]
    fn quality_bounds() {
        assert!(validate_quality(0).is_err());
        assert!(validate_quality(1).is_ok());
        assert!(validate_quality(100).is_ok());
        assert!(validate_quality(101).is_err());
    }

    #[test]
    fn encodes_jpeg_magic() {
        let img = DynamicImage::ImageRgb8(RgbImage::new(8, 8));
        let bytes = encode_to_jpeg(&img, 92).unwrap();
        assert_eq!(&bytes[0..2], &[0xFF, 0xD8]);
        assert_eq!(&bytes[bytes.len() - 2..], &[0xFF, 0xD9]);
    }
}
