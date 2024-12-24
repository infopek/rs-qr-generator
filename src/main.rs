use std::fs;
use std::path::PathBuf;

use clap::Parser;
use export::qr_image::export_png;

use crate::qr_generator::code::{Code, Version};

pub mod export;
pub mod qr_generator;

#[derive(Parser, Debug)]
struct Args {
    #[arg(short, long)]
    message: String,

    #[arg(short, long, value_parser = clap::builder::PossibleValuesParser::new(["1", "2", "3", "4", "10", "25", "40"]))]
    version: String,

    #[arg(short, long)]
    output_path: PathBuf,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Parse args
    let args = Args::parse();
    let msg = args.message;
    let ver = args.version;
    let output_path = args.output_path;
    println!(
        "Should produce a Version {} QR code, containing the message {}",
        ver, msg
    );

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
    println!("Your QR code will be saved at: {:?}", path);

    let mut code = Code::new(ver, msg);
    code.fill_constants();

    match export_png(&code, path) {
        Ok(()) => println!("Happy happy happy!"),
        Err(e) => eprintln!("Error: {}", e),
    };

    Ok(())
}
