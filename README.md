# livephoto-to-photo

[Live Photo to Photo](https://www.uwarp.design/livephoto-to-photo)

Rust library that extracts a still JPEG from an Apple Live Photo. Supports HEIC stills, `.mov` / `.mp4` video components, and `.livp` ZIP containers.

Crate: **`livephoto-to-photo`** on crates.io (version 0.1.0 prepared; **not published yet**).

Repository: <https://github.com/sherotree/livephoto-to-photo-rs>

## System requirements

Callers must install these system dependencies. Missing tools produce a clear `MissingDependency` / decode error rather than a silent failure.

### HEIC (feature `heic`, enabled by default)

Requires **libheif** and a HEVC decoder plugin:

- **Ubuntu/Debian**: `sudo apt-get install libheif-dev libheif-plugin-libde265`
- **macOS**: `brew install libheif`
- **Arch**: `sudo pacman -S libheif`

### Video (`.mov` / `.mp4`)

Requires the **`ffmpeg`** executable on `PATH`:

- **Ubuntu/Debian**: `sudo apt-get install ffmpeg`
- **macOS**: `brew install ffmpeg`
- **Arch**: `sudo pacman -S ffmpeg`

### `.livp`

No extra dependency beyond the above: `.livp` is a ZIP. The library prefers an embedded HEIC, then JPEG, then a video first frame.

## Install

```toml
[dependencies]
livephoto-to-photo = { git = "https://github.com/sherotree/livephoto-to-photo-rs" }
```

Disable HEIC (video / LIVP-with-JPEG only):

```toml
[dependencies]
livephoto-to-photo = { git = "https://github.com/sherotree/livephoto-to-photo-rs", default-features = false }
```

## Quick start

```rust
use livephoto_to_photo::{extract_jpeg, LivePhotoFormat, DEFAULT_QUALITY};

fn main() -> livephoto_to_photo::Result<()> {
    // HEIC key photo (usually the sharpest still)
    let heic = std::fs::read("IMG_1234.heic")?;
    let jpeg = extract_jpeg(&heic, LivePhotoFormat::Heic, DEFAULT_QUALITY)?;
    std::fs::write("output.jpg", jpeg)?;

    // Video component — first frame
    let video = std::fs::read("IMG_1234.mov")?;
    let jpeg = extract_jpeg(&video, LivePhotoFormat::Video, DEFAULT_QUALITY)?;
    std::fs::write("from_video.jpg", jpeg)?;

    // Auto-detect from magic bytes
    let data = std::fs::read("IMG_1234.livp")?;
    let jpeg = extract_jpeg(&data, LivePhotoFormat::Auto, 92)?;
    std::fs::write("from_livp.jpg", jpeg)?;

    Ok(())
}
```

Or from a path (extension + magic sniffing):

```rust
use livephoto_to_photo::{extract_jpeg_from_path, DEFAULT_QUALITY};

let jpeg = extract_jpeg_from_path("IMG_1234.heic", DEFAULT_QUALITY)?;
```

## API

| Export | Role |
| --- | --- |
| `extract_jpeg(data, format, quality)` | Extract JPEG from bytes |
| `extract_jpeg_from_path(path, quality)` | Extract JPEG from a file path |
| `extract_jpeg_from_heic(data, quality)` | Decode HEIC → JPEG |
| `extract_jpeg_from_video(data, quality)` | First video frame → JPEG |
| `extract_jpeg_from_livp(data, quality)` | Open `.livp` ZIP → JPEG |
| `detect_format(data)` | Sniff HEIC / video / LIVP |
| `dependency_status()` | Check `ffmpeg` / libheif availability |
| `LivePhotoFormat` | `Heic`, `Video`, `Livp`, `Auto` |
| `DEFAULT_QUALITY` | `92` |
| `validate_quality(q)` | Ensure quality is `1..=100` |
| `LivePhotoError` | Typed errors including `MissingDependency` |

### JPEG quality

Values are `1..=100`. **92** matches the reference tool default; 90–95 is a good sharing range.

### Format notes

- **HEIC**: the Live Photo key still — usually sharper than a video frame.
- **Video**: extracts the **first** decoded frame via `ffmpeg`.
- **LIVP**: ZIP containing HEIC and/or video (and sometimes JPEG).

## CLI

```bash
cargo run --features cli -- IMG_1234.heic -o still.jpg -q 92
cargo run --features cli -- --deps
```

## Examples

```bash
cargo run --example basic
```

## Checks

```bash
cargo fmt --check
cargo check
cargo test
cargo clippy --all-targets -- -D warnings
cargo doc --no-deps
```

## License

MIT. See [LICENSE](./LICENSE).

Author: Sherotree (<https://github.com/sherotree>)
