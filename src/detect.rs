//! Input format sniffing from magic bytes / ZIP headers.

use crate::{LivePhotoError, Result};

/// Format of Live Photo input bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LivePhotoFormat {
    /// HEIC/HEIF still (key photo).
    Heic,
    /// Video component (`.mov` / `.mp4`).
    Video,
    /// `.livp` ZIP container (HEIC + video).
    Livp,
    /// Sniff format from magic bytes.
    Auto,
}

/// Detect format from magic bytes.
pub fn detect_format(data: &[u8]) -> Result<LivePhotoFormat> {
    if data.len() < 12 {
        return Err(LivePhotoError::UnsupportedFormat(
            "file too small to identify".into(),
        ));
    }

    // ZIP / LIVP
    if data.starts_with(b"PK\x03\x04") || data.starts_with(b"PK\x05\x06") {
        return Ok(LivePhotoFormat::Livp);
    }

    // ISO BMFF: size + "ftyp" + brand
    if &data[4..8] == b"ftyp" {
        let brand = &data[8..12];
        if is_heif_brand(brand) || has_heif_compatible_brand(data) {
            return Ok(LivePhotoFormat::Heic);
        }
        return Ok(LivePhotoFormat::Video);
    }

    Err(LivePhotoError::UnsupportedFormat(
        "expected HEIC, video (MOV/MP4), or LIVP (ZIP)".into(),
    ))
}

fn is_heif_brand(brand: &[u8]) -> bool {
    matches!(
        brand,
        b"heic" | b"heix" | b"hevc" | b"hevx" | b"heim" | b"heis" | b"mif1" | b"msf1" | b"heif"
    )
}

fn has_heif_compatible_brand(data: &[u8]) -> bool {
    // compatible brands follow major brand; scan a short window
    let end = data.len().min(64);
    let window = &data[8..end];
    for chunk in window.windows(4) {
        if is_heif_brand(chunk) {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_heic() {
        let bytes = [
            0, 0, 0, 0x18, b'f', b't', b'y', b'p', b'h', b'e', b'i', b'c', 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0,
        ];
        assert_eq!(detect_format(&bytes).unwrap(), LivePhotoFormat::Heic);
    }

    #[test]
    fn detects_mp4() {
        let bytes = [
            0, 0, 0, 0x18, b'f', b't', b'y', b'p', b'i', b's', b'o', b'm', 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0,
        ];
        assert_eq!(detect_format(&bytes).unwrap(), LivePhotoFormat::Video);
    }

    #[test]
    fn detects_livp_zip() {
        let bytes = b"PK\x03\x04........";
        assert_eq!(detect_format(bytes).unwrap(), LivePhotoFormat::Livp);
    }

    #[test]
    fn rejects_unknown() {
        assert!(detect_format(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]).is_err());
    }
}
