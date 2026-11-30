//! Extract still JPEG images from Apple Live Photos.
//!
//! Reference tool: <https://www.uwarp.design/livephoto-to-photo>
//!
//! Live Photos combine a high-resolution still (often HEIC) with a short video
//! clip (MOV/MP4). This library extracts a single JPEG from HEIC, video, or a
//! `.livp` ZIP container.
//!
//! # System requirements
//!
//! - **HEIC** (feature `heic`, enabled by default): requires the `libheif`
//!   shared library and a HEVC/AV1 decoder plugin (e.g. `libheif-plugin-libde265`).
//!   - Ubuntu/Debian: `sudo apt-get install libheif-dev libheif-plugin-libde265`
//!   - macOS: `brew install libheif`
//!
//! - **Video** (MOV/MP4): requires the `ffmpeg` executable on `PATH`.
//!   - Ubuntu/Debian: `sudo apt-get install ffmpeg`
//!   - macOS: `brew install ffmpeg`
//!
//! If a dependency is missing, the corresponding extract call returns
//! [`LivePhotoError::MissingDependency`] with install guidance.
//!
//! # Quick start
//!
//! ```no_run
//! use livephoto_to_photo::{extract_jpeg, LivePhotoFormat, DEFAULT_QUALITY};
//!
//! # fn main() -> livephoto_to_photo::Result<()> {
//! let data = std::fs::read("IMG_1234.heic")?;
//! let jpeg = extract_jpeg(&data, LivePhotoFormat::Heic, DEFAULT_QUALITY)?;
//! std::fs::write("output.jpg", jpeg)?;
//! # Ok(())
//! # }
//! ```

#![deny(missing_docs)]
#![forbid(unsafe_code)]

use std::fs;
use std::path::Path;

mod detect;
mod heic;
mod jpeg;
mod livp;
mod video;

pub use detect::{detect_format, LivePhotoFormat};
pub use jpeg::{encode_to_jpeg, validate_quality, JpegQuality, DEFAULT_QUALITY};

use thiserror::Error;

/// Errors produced while extracting a still JPEG from a Live Photo.
#[derive(Error, Debug)]
pub enum LivePhotoError {
    /// Filesystem or temporary-file I/O failure.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// JPEG encode/decode failure from the `image` crate.
    #[error("image error: {0}")]
    Image(#[from] image::ImageError),

    /// HEIC/HEIF decode failure (libheif).
    #[error("HEIC error: {0}")]
    Heic(String),

    /// Video frame extraction failure (ffmpeg).
    #[error("video error: {0}")]
    Video(String),

    /// `.livp` ZIP container parse failure.
    #[error("LIVP error: {0}")]
    Livp(String),

    /// Input bytes / path did not match a supported Live Photo format.
    #[error("unsupported format: {0}")]
    UnsupportedFormat(String),

    /// A required system tool or library is not available.
    #[error("missing dependency: {0}")]
    MissingDependency(String),

    /// Optional Cargo feature was not enabled at build time.
    #[error("feature not enabled: {0}")]
    FeatureNotEnabled(String),

    /// JPEG quality was outside the valid 1..=100 range.
    #[error("invalid JPEG quality {0}: must be 1-100")]
    InvalidQuality(u8),
}

/// Result alias for this crate.
pub type Result<T> = std::result::Result<T, LivePhotoError>;

/// Extract a JPEG still from Live Photo bytes.
///
/// `quality` is JPEG quality in the range `1..=100` (see [`DEFAULT_QUALITY`]).
///
/// Prefer [`LivePhotoFormat::Heic`] when you have the still exported from Photos;
/// use [`LivePhotoFormat::Video`] for the `.mov` / `.mp4` component; use
/// [`LivePhotoFormat::Livp`] for Huawei/Xiaomi-style `.livp` ZIPs; or
/// [`LivePhotoFormat::Auto`] to sniff magic bytes.
pub fn extract_jpeg(data: &[u8], format: LivePhotoFormat, quality: u8) -> Result<Vec<u8>> {
    let quality = validate_quality(quality)?;
    let format = match format {
        LivePhotoFormat::Auto => detect_format(data)?,
        other => other,
    };

    match format {
        LivePhotoFormat::Heic => extract_jpeg_from_heic(data, quality),
        LivePhotoFormat::Video => extract_jpeg_from_video(data, quality),
        LivePhotoFormat::Livp => extract_jpeg_from_livp(data, quality),
        LivePhotoFormat::Auto => unreachable!("Auto resolved above"),
    }
}

/// Extract a JPEG still from a filesystem path.
///
/// Format is inferred from the file extension when possible, otherwise from
/// magic bytes.
pub fn extract_jpeg_from_path<P: AsRef<Path>>(path: P, quality: u8) -> Result<Vec<u8>> {
    let path = path.as_ref();
    let data = fs::read(path)?;
    let format = format_from_path(path).unwrap_or(LivePhotoFormat::Auto);
    extract_jpeg(&data, format, quality)
}

/// Decode a HEIC/HEIF still and encode it as JPEG.
///
/// Requires the `heic` feature and a working `libheif` installation.
pub fn extract_jpeg_from_heic(data: &[u8], quality: u8) -> Result<Vec<u8>> {
    let quality = validate_quality(quality)?;
    heic::decode_heic_to_jpeg(data, quality)
}

/// Grab the first video frame and encode it as JPEG.
///
/// Requires the `ffmpeg` executable on `PATH`.
pub fn extract_jpeg_from_video(data: &[u8], quality: u8) -> Result<Vec<u8>> {
    let quality = validate_quality(quality)?;
    video::extract_first_frame_to_jpeg(data, quality)
}

/// Open a `.livp` ZIP and extract a still JPEG (HEIC preferred, then JPEG, then video).
pub fn extract_jpeg_from_livp(data: &[u8], quality: u8) -> Result<Vec<u8>> {
    let quality = validate_quality(quality)?;
    livp::extract_from_livp(data, quality)
}

/// Report whether required system dependencies are available.
pub fn dependency_status() -> DependencyStatus {
    DependencyStatus {
        ffmpeg: video::ffmpeg_available(),
        libheif: heic::libheif_available(),
    }
}

/// Availability of optional system dependencies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DependencyStatus {
    /// `ffmpeg` executable found on `PATH`.
    pub ffmpeg: bool,
    /// `libheif` usable (feature enabled and library loads).
    pub libheif: bool,
}

fn format_from_path(path: &Path) -> Option<LivePhotoFormat> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    match ext.as_str() {
        "heic" | "heif" | "hif" => Some(LivePhotoFormat::Heic),
        "mov" | "mp4" | "m4v" | "qt" => Some(LivePhotoFormat::Video),
        "livp" => Some(LivePhotoFormat::Livp),
        "jpg" | "jpeg" => None,
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_quality_is_valid() {
        assert!(validate_quality(DEFAULT_QUALITY).is_ok());
    }

    #[test]
    fn path_extension_mapping() {
        assert_eq!(
            format_from_path(Path::new("a.HEIC")),
            Some(LivePhotoFormat::Heic)
        );
        assert_eq!(
            format_from_path(Path::new("a.mov")),
            Some(LivePhotoFormat::Video)
        );
        assert_eq!(
            format_from_path(Path::new("a.livp")),
            Some(LivePhotoFormat::Livp)
        );
    }
}
