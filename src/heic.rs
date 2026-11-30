//! HEIC/HEIF decoding via libheif.

use crate::jpeg::encode_to_jpeg;
use crate::{LivePhotoError, Result};
use image::{DynamicImage, RgbImage};

#[cfg(feature = "heic")]
use libheif_rs::{ColorSpace, HeifContext, LibHeif, RgbChroma};

/// Whether the `heic` feature is enabled (compile-time check for callers).
pub fn libheif_available() -> bool {
    cfg!(feature = "heic")
}

/// Decode HEIC bytes to JPEG.
pub fn decode_heic_to_jpeg(data: &[u8], quality: u8) -> Result<Vec<u8>> {
    #[cfg(feature = "heic")]
    {
        decode_with_libheif(data, quality)
    }

    #[cfg(not(feature = "heic"))]
    {
        let _ = (data, quality);
        Err(LivePhotoError::FeatureNotEnabled(
            "heic — rebuild with `--features heic` (requires libheif)".into(),
        ))
    }
}

#[cfg(feature = "heic")]
fn decode_with_libheif(data: &[u8], quality: u8) -> Result<Vec<u8>> {
    let lib_heif = LibHeif::new();

    let ctx = HeifContext::read_from_bytes(data)
        .map_err(|e| LivePhotoError::Heic(format!("failed to read HEIC: {e}")))?;

    let handle = ctx
        .primary_image_handle()
        .map_err(|e| LivePhotoError::Heic(format!("failed to get primary image: {e}")))?;

    let image = lib_heif
        .decode(&handle, ColorSpace::Rgb(RgbChroma::Rgb), None)
        .map_err(|e| {
            LivePhotoError::Heic(format!(
                "failed to decode HEIC (is a HEVC/AV1 libheif plugin installed?): {e}"
            ))
        })?;

    let width = image.width();
    let height = image.height();
    let planes = image.planes();
    let plane = planes
        .interleaved
        .ok_or_else(|| LivePhotoError::Heic("decoded HEIC has no interleaved RGB plane".into()))?;

    let rgb = copy_plane_rgb(plane.data, plane.stride, width, height)?;
    let img = RgbImage::from_raw(width, height, rgb)
        .ok_or_else(|| LivePhotoError::Heic("failed to build RGB image from HEIC plane".into()))?;

    encode_to_jpeg(&DynamicImage::ImageRgb8(img), quality)
}

#[cfg(feature = "heic")]
fn copy_plane_rgb(data: &[u8], stride: usize, width: u32, height: u32) -> Result<Vec<u8>> {
    let width = width as usize;
    let height = height as usize;
    let row_bytes = width
        .checked_mul(3)
        .ok_or_else(|| LivePhotoError::Heic("image dimensions overflow".into()))?;

    if stride < row_bytes {
        return Err(LivePhotoError::Heic(format!(
            "invalid stride {stride} for width {width}"
        )));
    }

    let mut out = Vec::with_capacity(row_bytes * height);
    for y in 0..height {
        let start = y * stride;
        let end = start + row_bytes;
        if end > data.len() {
            return Err(LivePhotoError::Heic(
                "HEIC plane data shorter than expected".into(),
            ));
        }
        out.extend_from_slice(&data[start..end]);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_garbage() {
        let result = decode_heic_to_jpeg(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11], 92);
        assert!(result.is_err());
    }
}
