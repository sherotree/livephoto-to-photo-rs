use livephoto_to_photo::{dependency_status, extract_jpeg, LivePhotoFormat, DEFAULT_QUALITY};

fn main() -> livephoto_to_photo::Result<()> {
    let status = dependency_status();
    println!("ffmpeg: {}", if status.ffmpeg { "ok" } else { "missing" });
    println!(
        "libheif feature: {}",
        if status.libheif {
            "enabled"
        } else {
            "disabled"
        }
    );

    let heic = include_bytes!("../tests/fixtures/sample.heic");
    let jpeg = extract_jpeg(heic, LivePhotoFormat::Heic, DEFAULT_QUALITY)?;
    println!("HEIC → JPEG: {} bytes", jpeg.len());

    let mp4 = include_bytes!("../tests/fixtures/sample.mp4");
    let jpeg = extract_jpeg(mp4, LivePhotoFormat::Video, DEFAULT_QUALITY)?;
    println!("MP4  → JPEG: {} bytes", jpeg.len());

    let livp = include_bytes!("../tests/fixtures/sample.livp");
    let jpeg = extract_jpeg(livp, LivePhotoFormat::Livp, DEFAULT_QUALITY)?;
    println!("LIVP → JPEG: {} bytes", jpeg.len());

    Ok(())
}
