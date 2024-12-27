use core::panic;
use std::fs;

use crate::qr_generator::cell::{Cell, Direction, State, Type};

pub trait Code {
    fn new(message: String) -> Self;
}

pub struct Code2 {
    message: String,
    cells: Vec<Cell>,
}

impl Code for Code2 {
    fn new(message: String) -> Self {
        // Read base file, setup constants, types, and data travel directions
        let contents = fs::read_to_string("qr-bases/ver2.txt")
            .expect("Should have been able to read the file");
        let lines: Vec<_> = contents.lines().collect();
        let size: usize = lines[0].len();
        let mut cells: Vec<Cell> = Vec::with_capacity(size * size);
        for line in lines {
            for c in line.chars() {
                let cell = match parse_char(&c) {
                    Ok(cell) => cell,
                    Err(e) => {
                        eprintln!("Error, could not create QR code: {e}");
                        std::process::exit(1);
                    }
                };
                cells.push(cell);
            }
        }

        // Data in bytes + padding

        Code2 { message, cells }
    }
}

fn parse_char(c: &char) -> Result<Cell, Box<dyn std::error::Error>> {
    let mut cell = Cell::new();
    match c {
        '1' => {
            cell.dir = Some(Direction::North);
            cell.r#type = Some(Type::Data);
        }
        '2' => {
            cell.dir = Some(Direction::NorthWest);
            cell.r#type = Some(Type::Data);
        }
        '3' => {
            cell.dir = Some(Direction::West);
            cell.r#type = Some(Type::Data);
        }
        '4' => {
            cell.dir = Some(Direction::SouthWest);
            cell.r#type = Some(Type::Data);
        }
        '5' => {
            cell.dir = Some(Direction::South);
            cell.r#type = Some(Type::Data);
        }
        '6' => {
            cell.dir = Some(Direction::SoutEast);
            cell.r#type = Some(Type::Data);
        }
        '7' => {
            cell.dir = Some(Direction::East);
            cell.r#type = Some(Type::Data);
        }
        '8' => {
            cell.dir = Some(Direction::NorthEast);
            cell.r#type = Some(Type::Data);
        }
        'B' => {
            cell.state = Some(State::One);
            cell.r#type = Some(Type::Constant);
        }
        'W' => {
            cell.state = Some(State::Zero);
            cell.r#type = Some(Type::Constant);
        }
        'R' => {
            cell.state = Some(State::One);
            cell.r#type = Some(Type::Timing);
        }
        'T' => {
            cell.state = Some(State::Zero);
            cell.r#type = Some(Type::Timing);
        }
        'F' => {
            cell.r#type = Some(Type::Format);
        }
        'G' => {
            cell.dir = Some(Direction::Custom(-8, -1));
            cell.r#type = Some(Type::Data);
        }
        'O' => {
            cell.dir = Some(Direction::Custom(0, -2));
            cell.r#type = Some(Type::Data);
        }
        'Q' => {
            cell.dir = Some(Direction::Custom(2, 1));
            cell.r#type = Some(Type::Data);
        }
        'U' => {
            cell.dir = Some(Direction::Custom(-2, 1));
            cell.r#type = Some(Type::Data);
        }
        'V' => {
            cell.dir = Some(Direction::Custom(6, 1));
            cell.r#type = Some(Type::Data);
        }
        'X' => {
            cell.dir = Some(Direction::Custom(-6, 1));
            cell.r#type = Some(Type::Data);
        }
        'E' => {
            cell.r#type = Some(Type::Data);
        }
        _ => {
            return Err("Could not parse char".into());
        }
    };

    Ok(cell)
}
