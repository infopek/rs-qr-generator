// QR code generator. The goal is to be a standalone tool that can generate codes without external
// libraries.
//
// Supported QR code versions:
// - Version 2
//
// Improvements:
// - Instead of txt, use spec files that have char encoding for the qr code specified in them
// (direction, types, etc.)

use std::path::PathBuf;
use std::{fs, panic};

use clap::Parser;
use export::qr_image::export_png;

use crate::qr_generator::code::{Code, Code2};

pub mod export;
pub mod qr_generator;

#[derive(Debug, Clone)]
pub enum Version {
    Ver1,
    Ver2,
    Ver3,
    Ver4,
    Ver10,
    Ver25,
    Ver40,
}

/// Represents the error correction level
pub enum Level {
    L,
    M,
    Q,
    H,
}

#[derive(Parser, Debug)]
struct Args {
    #[arg(short, long)]
    message: String,

    #[arg(short, long, value_parser = clap::builder::PossibleValuesParser::new(["L", "M", "Q", "H"]))]
    level: String,

    #[arg(short, long)]
    output_path: PathBuf,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Parse args
    let args = Args::parse();
    let msg = args.message;
    let level = args.level;
    let output_path = args.output_path;

    // Create output path if does not exist
    let mut path = output_path.clone();
    if path.extension() != Some("png".as_ref()) {
        path.set_extension("png");
    }

    if let Some(parent) = path.parent() {
        if !parent.exists() {
            if let Err(e) = fs::create_dir_all(parent) {
                eprintln!("Failed to create directory: {}", e);
                std::process::exit(1);
            }
        }
    }

    // Generate QR code
    // TODO: Version should be dynamically chosen based on message and level
    let level = match level.as_str() {
        "L" => Level::L,
        "M" => Level::M,
        "Q" => Level::Q,
        "H" => Level::H,
        _ => {
            panic!("Should have been caught by arg parser");
        }
    };
    let version = get_version(&msg, &level);
    let code = match version {
        Version::Ver2 => Code2::new(msg, level),
        _ => {
            panic!("Not implemented");
        }
    };

    match export_png(&code, &path) {
        Ok(()) => println!("QR code saved to {:?}", &path),
        Err(e) => eprintln!("Error: {}", e),
    };

    Ok(())
}

pub fn get_version(message: &str, level: &Level) -> Version {
    const VERSION_PROGRESSION: [Version; 1] = [Version::Ver2];
    for version in VERSION_PROGRESSION.iter() {
        if can_fit(message, &version, level) {
            return version.clone();
        }
    }

    panic!("Message too large to fit in implemented versions");
}

pub fn max_capacity(version: &Version, level: &Level) -> usize {
    const CAPACITIES: [usize; 4] = [32, 26, 20, 14];

    let level_idx = match level {
        Level::L => 0,
        Level::M => 1,
        Level::Q => 2,
        Level::H => 3,
    };

    CAPACITIES[level_idx]
}

pub fn can_fit(message: &str, version: &Version, level: &Level) -> bool {
    const METADATA_BYTES: [f64; 1] = [1.5];
    let metadata_idx = match version {
        Version::Ver2 => 0,
        _ => {
            panic!("Not implemented");
        }
    };

    let max_capacity = max_capacity(version, level);
    let metadata_bytes = METADATA_BYTES[metadata_idx];
    let available_bytes = max_capacity as f64 - metadata_bytes;

    message.len() as f64 <= available_bytes
}
