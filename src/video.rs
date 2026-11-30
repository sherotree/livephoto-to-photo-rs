//! First-frame extraction from Live Photo video via the `ffmpeg` CLI.

use crate::jpeg::encode_to_jpeg;
use crate::{LivePhotoError, Result};
use image::io::Reader as ImageReader;
use std::io::Cursor;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

/// Whether `ffmpeg` is available on `PATH`.
pub fn ffmpeg_available() -> bool {
    find_ffmpeg().is_some()
}

fn find_ffmpeg() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("FFMPEG_PATH") {
        let candidate = PathBuf::from(path);
        if candidate.is_file() {
            return Some(candidate);
        }
    }

    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        for name in ["ffmpeg", "ffmpeg.exe"] {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

fn require_ffmpeg() -> Result<PathBuf> {
    find_ffmpeg().ok_or_else(|| {
        LivePhotoError::MissingDependency(
            "ffmpeg not found on PATH. Install it (e.g. `sudo apt-get install ffmpeg` or `brew install ffmpeg`) and retry.".into(),
        )
    })
}

/// Extract the first decoded video frame and encode as JPEG.
pub fn extract_first_frame_to_jpeg(data: &[u8], quality: u8) -> Result<Vec<u8>> {
    let ffmpeg = require_ffmpeg()?;

    let work = temp_work_dir()?;
    let input = work.join("input.bin");
    let frame = work.join("frame.png");

    std::fs::write(&input, data)?;

    let status = Command::new(&ffmpeg)
        .args(["-hide_banner", "-loglevel", "error", "-y", "-i"])
        .arg(&input)
        .args(["-frames:v", "1", "-update", "1"])
        .arg(&frame)
        .status()
        .map_err(|e| LivePhotoError::Video(format!("failed to spawn ffmpeg: {e}")))?;

    if !status.success() {
        let _ = std::fs::remove_dir_all(&work);
        return Err(LivePhotoError::Video(
            "ffmpeg could not decode a video frame from the input (is it a valid MOV/MP4?)".into(),
        ));
    }

    let png_bytes = std::fs::read(&frame).map_err(|e| {
        let _ = std::fs::remove_dir_all(&work);
        LivePhotoError::Video(format!("ffmpeg did not write a frame: {e}"))
    })?;
    let _ = std::fs::remove_dir_all(&work);

    let img = ImageReader::new(Cursor::new(png_bytes))
        .with_guessed_format()
        .map_err(|e| LivePhotoError::Video(format!("failed to read extracted frame: {e}")))?
        .decode()
        .map_err(|e| LivePhotoError::Video(format!("failed to decode extracted frame: {e}")))?;

    encode_to_jpeg(&img, quality)
}

fn temp_work_dir() -> Result<PathBuf> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "livephoto-to-photo-{}-{}",
        std::process::id(),
        nanos
    ));
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_or_invalid_video_errors() {
        let err = extract_first_frame_to_jpeg(b"not-a-video!!!!", 92).unwrap_err();
        match err {
            LivePhotoError::MissingDependency(_) | LivePhotoError::Video(_) => {}
            other => panic!("unexpected error: {other}"),
        }
    }
}
