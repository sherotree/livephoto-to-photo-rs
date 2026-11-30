use livephoto_to_photo::{
    dependency_status, detect_format, extract_jpeg, extract_jpeg_from_heic, extract_jpeg_from_livp,
    extract_jpeg_from_path, extract_jpeg_from_video, validate_quality, LivePhotoError,
    LivePhotoFormat, DEFAULT_QUALITY,
};
use std::path::PathBuf;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

fn read_fixture(name: &str) -> Vec<u8> {
    std::fs::read(fixture(name)).unwrap_or_else(|e| panic!("missing fixture {name}: {e}"))
}

fn assert_jpeg(bytes: &[u8]) {
    assert!(bytes.len() > 4, "JPEG too small");
    assert_eq!(&bytes[0..2], &[0xFF, 0xD8], "missing SOI");
    assert_eq!(&bytes[bytes.len() - 2..], &[0xFF, 0xD9], "missing EOI");
}

#[test]
fn detects_fixture_formats() {
    assert_eq!(
        detect_format(&read_fixture("sample.heic")).unwrap(),
        LivePhotoFormat::Heic
    );
    assert_eq!(
        detect_format(&read_fixture("sample.mp4")).unwrap(),
        LivePhotoFormat::Video
    );
    assert_eq!(
        detect_format(&read_fixture("sample.livp")).unwrap(),
        LivePhotoFormat::Livp
    );
}

#[test]
fn quality_validation() {
    assert!(validate_quality(0).is_err());
    assert!(validate_quality(DEFAULT_QUALITY).is_ok());
    assert!(validate_quality(101).is_err());
}

#[test]
fn extract_from_heic_fixture() {
    let data = read_fixture("sample.heic");
    let jpeg = extract_jpeg_from_heic(&data, DEFAULT_QUALITY).expect("HEIC extract");
    assert_jpeg(&jpeg);

    let auto = extract_jpeg(&data, LivePhotoFormat::Auto, 85).expect("auto HEIC");
    assert_jpeg(&auto);
}

#[test]
fn extract_from_video_fixture() {
    let status = dependency_status();
    assert!(
        status.ffmpeg,
        "ffmpeg must be installed to run video fixture tests"
    );

    let data = read_fixture("sample.mp4");
    let jpeg = extract_jpeg_from_video(&data, DEFAULT_QUALITY).expect("video extract");
    assert_jpeg(&jpeg);

    let auto = extract_jpeg(&data, LivePhotoFormat::Auto, 80).expect("auto video");
    assert_jpeg(&auto);
}

#[test]
fn extract_from_livp_with_heic() {
    let data = read_fixture("sample.livp");
    let jpeg = extract_jpeg_from_livp(&data, DEFAULT_QUALITY).expect("livp extract");
    assert_jpeg(&jpeg);
}

#[test]
fn extract_from_livp_with_jpeg_only() {
    let data = read_fixture("sample-jpeg.livp");
    let jpeg = extract_jpeg_from_livp(&data, DEFAULT_QUALITY).expect("jpeg livp");
    assert_jpeg(&jpeg);
}

#[test]
fn extract_from_path_by_extension() {
    let jpeg = extract_jpeg_from_path(fixture("sample.heic"), 90).expect("path heic");
    assert_jpeg(&jpeg);

    let jpeg = extract_jpeg_from_path(fixture("sample.mp4"), 90).expect("path mp4");
    assert_jpeg(&jpeg);

    let jpeg = extract_jpeg_from_path(fixture("sample.livp"), 90).expect("path livp");
    assert_jpeg(&jpeg);
}

#[test]
fn invalid_input_errors_clearly() {
    let err = extract_jpeg(b"hello world!!", LivePhotoFormat::Auto, 92).unwrap_err();
    assert!(matches!(err, LivePhotoError::UnsupportedFormat(_)));

    let err = extract_jpeg_from_heic(b"not-heic-data!!", 92).unwrap_err();
    assert!(matches!(err, LivePhotoError::Heic(_)));
}

#[test]
fn invalid_quality_rejected_before_decode() {
    let data = read_fixture("sample.heic");
    let err = extract_jpeg(&data, LivePhotoFormat::Heic, 0).unwrap_err();
    assert!(matches!(err, LivePhotoError::InvalidQuality(0)));
}
