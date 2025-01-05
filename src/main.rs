// QR code generator. The goal is to be a standalone tool that can generate codes without external
// libraries.
//
// Supported QR code versions:
// - Version 2
//
// Improvements:
// - Instead of txt, use spec files that have char encoding for the qr code specified in them
// (direction, types, etc.)

use std::fs;
use std::path::PathBuf;

use clap::Parser;
use export::qr_image::export_png;
use qr_generator::utils::get_qr_params;

use crate::qr_generator::code::{Code, Code2};
use crate::qr_generator::gf::GF256;

pub mod export;
pub mod qr_generator;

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
    let message = args.message;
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
    let params = get_qr_params(&message, &level);
    let gf256 = GF256::new();
    let code = Code2::new(message, params, gf256).generate();

    match export_png(&code, &path) {
        Ok(()) => println!("QR code saved to {:?}", &path),
        Err(e) => eprintln!("Error: {}", e),
    };

    Ok(())
}
