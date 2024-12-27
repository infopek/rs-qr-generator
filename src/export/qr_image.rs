use std::path::PathBuf;

use image::{GenericImage, Rgb, RgbImage};

use crate::qr_generator::cell::{State, Type};
use crate::Code;

pub fn export_png(code: &impl Code, path: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    //let cell_size: u32 = if *code.size() < 50 {
    //    20
    //} else if *code.size() < 120 {
    //    7
    //} else {
    //    4
    //};
    //
    //let img_size = code.size() * cell_size;
    //let mut img = RgbImage::new(img_size, img_size);
    //
    //for x in 0u32..*code.size() {
    //    for y in 0u32..*code.size() {
    //        let mut color = match code.state_at((y, x)) {
    //            State::Black => Rgb([0, 0, 0]),
    //            State::White => Rgb([255, 255, 255]),
    //            State::Nothing => Rgb([128, 128, 128]),
    //        };
    //
    //        if *code.type_at((y, x)) == Type::Format {
    //            color = Rgb([128, 72, 32]);
    //        }
    //
    //        for dx in 0..cell_size {
    //            for dy in 0..cell_size {
    //                let pixel_x = x * cell_size + dx;
    //                let pixel_y = y * cell_size + dy;
    //                img.put_pixel(pixel_x, pixel_y, color);
    //            }
    //        }
    //    }
    //}
    //
    //img.save(path)?;

    Ok(())
}
