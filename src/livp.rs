//! `.livp` ZIP container support (HEIC + video bundle).

use crate::detect::{detect_format, LivePhotoFormat};
use crate::heic;
use crate::video;
use crate::{LivePhotoError, Result};
use std::io::{Cursor, Read};
use zip::ZipArchive;

/// Extract a still JPEG from a `.livp` (ZIP) archive.
///
/// Preference order inside the archive:
/// 1. HEIC/HEIF still
/// 2. Embedded JPEG
/// 3. Video first frame (MOV/MP4)
pub fn extract_from_livp(data: &[u8], quality: u8) -> Result<Vec<u8>> {
    let cursor = Cursor::new(data);
    let mut archive = ZipArchive::new(cursor)
        .map_err(|e| LivePhotoError::Livp(format!("not a valid ZIP/LIVP archive: {e}")))?;

    if archive.is_empty() {
        return Err(LivePhotoError::Livp("LIVP archive is empty".into()));
    }

    let mut heic_bytes: Option<Vec<u8>> = None;
    let mut jpeg_bytes: Option<Vec<u8>> = None;
    let mut video_bytes: Option<Vec<u8>> = None;

    for i in 0..archive.len() {
        let mut file = archive
            .by_index(i)
            .map_err(|e| LivePhotoError::Livp(format!("failed to read ZIP entry: {e}")))?;

        if file.is_dir() {
            continue;
        }

        let name = file.name().to_ascii_lowercase();
        let mut buf = Vec::new();
        file.read_to_end(&mut buf)
            .map_err(|e| LivePhotoError::Livp(format!("failed to read `{name}`: {e}")))?;

        if name.ends_with(".heic")
            || name.ends_with(".heif")
            || name.ends_with(".hif")
            || matches!(detect_format(&buf), Ok(LivePhotoFormat::Heic))
        {
            heic_bytes = Some(buf);
        } else if name.ends_with(".jpg") || name.ends_with(".jpeg") || is_jpeg(&buf) {
            jpeg_bytes = Some(buf);
        } else if name.ends_with(".mov")
            || name.ends_with(".mp4")
            || name.ends_with(".m4v")
            || matches!(detect_format(&buf), Ok(LivePhotoFormat::Video))
        {
            video_bytes = Some(buf);
        }
    }

    if let Some(heic) = heic_bytes {
        return heic::decode_heic_to_jpeg(&heic, quality);
    }

    if let Some(jpeg) = jpeg_bytes {
        if is_jpeg(&jpeg) {
            return Ok(jpeg);
        }
        // Re-encode if needed
        let img = image::load_from_memory(&jpeg)
            .map_err(|e| LivePhotoError::Livp(format!("embedded JPEG unreadable: {e}")))?;
        return crate::jpeg::encode_to_jpeg(&img, quality);
    }

    if let Some(video) = video_bytes {
        return video::extract_first_frame_to_jpeg(&video, quality);
    }

    Err(LivePhotoError::Livp(
        "LIVP archive contains no HEIC, JPEG, or video entry".into(),
    ))
}

fn is_jpeg(data: &[u8]) -> bool {
    data.len() >= 3 && data[0] == 0xFF && data[1] == 0xD8 && data[2] == 0xFF
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use zip::write::FileOptions;
    use zip::ZipWriter;

    #[test]
    fn empty_zip_errors() {
        let mut buf = Cursor::new(Vec::new());
        {
            let mut zip = ZipWriter::new(&mut buf);
            zip.finish().unwrap();
        }
        let err = extract_from_livp(&buf.into_inner(), 92).unwrap_err();
        assert!(matches!(err, LivePhotoError::Livp(_)));
    }

    #[test]
    fn prefers_embedded_jpeg() {
        let mut buf = Cursor::new(Vec::new());
        {
            let mut zip = ZipWriter::new(&mut buf);
            // Minimal JPEG (SOI + EOI) — returned as-is when magic matches
            let jpeg = vec![0xFF, 0xD8, 0xFF, 0xD9];
            zip.start_file("still.jpg", FileOptions::default()).unwrap();
            zip.write_all(&jpeg).unwrap();
            zip.finish().unwrap();
        }
        let out = extract_from_livp(&buf.into_inner(), 92).unwrap();
        assert_eq!(&out[0..2], &[0xFF, 0xD8]);
    }
}
