//! Small CLI for extracting a still JPEG from a Live Photo file.

use livephoto_to_photo::{
    dependency_status, extract_jpeg_from_path, LivePhotoError, DEFAULT_QUALITY,
};
use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args = env::args().skip(1).collect::<Vec<_>>();
    if args.is_empty() || args.iter().any(|a| a == "-h" || a == "--help") {
        print_usage();
        return if args.is_empty() {
            ExitCode::FAILURE
        } else {
            ExitCode::SUCCESS
        };
    }

    let mut quality = DEFAULT_QUALITY;
    let mut input: Option<PathBuf> = None;
    let mut output: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-q" | "--quality" => {
                i += 1;
                let Some(raw) = args.get(i) else {
                    eprintln!("error: --quality requires a value 1-100");
                    return ExitCode::FAILURE;
                };
                match raw.parse::<u8>() {
                    Ok(q) => quality = q,
                    Err(_) => {
                        eprintln!("error: invalid quality `{raw}`");
                        return ExitCode::FAILURE;
                    }
                }
            }
            "-o" | "--output" => {
                i += 1;
                let Some(path) = args.get(i) else {
                    eprintln!("error: --output requires a path");
                    return ExitCode::FAILURE;
                };
                output = Some(PathBuf::from(path));
            }
            "--deps" => {
                let status = dependency_status();
                println!("ffmpeg: {}", if status.ffmpeg { "ok" } else { "missing" });
                println!(
                    "libheif: {}",
                    if status.libheif {
                        "ok (feature enabled)"
                    } else {
                        "unavailable"
                    }
                );
                return ExitCode::SUCCESS;
            }
            flag if flag.starts_with('-') => {
                eprintln!("error: unknown option `{flag}`");
                print_usage();
                return ExitCode::FAILURE;
            }
            path => {
                if input.is_some() {
                    eprintln!("error: multiple input paths provided");
                    return ExitCode::FAILURE;
                }
                input = Some(PathBuf::from(path));
            }
        }
        i += 1;
    }

    let Some(input) = input else {
        eprintln!("error: input path required");
        print_usage();
        return ExitCode::FAILURE;
    };

    let output = output.unwrap_or_else(|| {
        let stem = input
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("output");
        input.with_file_name(format!("{stem}.jpg"))
    });

    match extract_jpeg_from_path(&input, quality) {
        Ok(jpeg) => match std::fs::write(&output, &jpeg) {
            Ok(()) => {
                println!("Wrote {} ({} bytes)", output.display(), jpeg.len());
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("error writing {}: {e}", output.display());
                ExitCode::FAILURE
            }
        },
        Err(e) => {
            eprintln!("error: {e}");
            if matches!(e, LivePhotoError::MissingDependency(_)) {
                eprintln!("hint: run `livephoto-to-photo --deps` to check system tools");
            }
            ExitCode::FAILURE
        }
    }
}

fn print_usage() {
    eprintln!(
        "\
livephoto-to-photo — extract a still JPEG from a Live Photo

Usage:
  livephoto-to-photo [OPTIONS] <INPUT>

Arguments:
  <INPUT>              HEIC, MOV/MP4, or LIVP file

Options:
  -o, --output <PATH>  Output JPEG path (default: <input-stem>.jpg)
  -q, --quality <N>    JPEG quality 1-100 (default: {DEFAULT_QUALITY})
      --deps           Print system dependency status
  -h, --help           Show this help"
    );
}
