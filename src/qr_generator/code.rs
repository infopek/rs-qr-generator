use core::panic;
use std::fs;

use crate::qr_generator::cell::{Cell, Direction, State, Type};
use crate::qr_generator::qr_data::QRData;
use crate::qr_generator::utils::{
    get_num_data, get_num_ecc, get_remainder_bits, max_bits, EncodingType, Level, QRParams, Version,
};

use super::gf::GF256;
use super::utils::{get_ec_integer, get_mask_fn, length_num_bits};

pub trait Code {
    fn size(&self) -> usize;

    fn level(&self) -> &Level;

    fn state_at(&self, row: usize, col: usize) -> &Option<State>;
    fn type_at(&self, row: usize, col: usize) -> &Option<Type>;
}

pub struct Code2 {
    message: String,
    cells: Vec<Cell>,
    size: usize,
    params: QRParams,
    gf: GF256,
}

impl Code for Code2 {
    fn size(&self) -> usize {
        self.size
    }

    fn level(&self) -> &Level {
        &self.params.level
    }

    fn state_at(&self, row: usize, col: usize) -> &Option<State> {
        &self.cells[row * self.size + col].state
    }

    fn type_at(&self, row: usize, col: usize) -> &Option<Type> {
        &self.cells[row * self.size + col].r#type
    }
}

impl Code2 {
    pub fn new(message: String, params: QRParams, gf: GF256) -> Self {
        // Read base file, setup constants, types, and data travel directions
        let version_number = match params.version {
            Version::Ver1 => "1",
            Version::Ver2 => "2",
            Version::Ver3 => "3",
            Version::Ver4 => "4",
            Version::Ver10 => "10",
            Version::Ver25 => "25",
            Version::Ver40 => "40",
        };
        let path = format!("qr-bases/ver{version_number}.txt");
        let contents = fs::read_to_string(path).expect("Should have been able to read the file");
        let lines: Vec<_> = contents.lines().collect();
        let size: usize = lines[0].len();

        let mut cells: Vec<Cell> = Vec::with_capacity(size * size);
        for line in lines {
            for c in line.chars() {
                let cell = match parse_char(&c) {
                    Ok(cell) => cell,
                    Err(e) => {
                        eprintln!("Error, could not create QR code: {e}");
                        panic!("Should have been able to parse spec file")
                    }
                };
                cells.push(cell);
            }
        }

        Code2 {
            message,
            cells,
            size,
            params,
            gf,
        }
    }

    pub fn generate(mut self) -> Self {
        // Insert codewords
        let string_data = self.encode().join("");
        let mut curr_pos = (self.size - 1, self.size - 1);
        for c in string_data.chars() {
            self.cells[curr_pos.0 * self.size + curr_pos.1].state = match c {
                '0' => Some(State::Zero),
                '1' => Some(State::One),
                _ => {
                    panic!("Should not happen");
                }
            };

            let cell = &self.cells[curr_pos.0 * self.size + curr_pos.1];
            if let Some(dir) = &cell.dir {
                let (row, col) = match dir {
                    Direction::Custom(r, c) => (*r, *c),
                    Direction::North => (-1, 0),
                    Direction::NorthWest => (-1, -1),
                    Direction::West => (0, -1),
                    Direction::SouthWest => (1, -1),
                    Direction::South => (1, 0),
                    Direction::SouthEast => (1, 1),
                    Direction::East => (0, 1),
                    Direction::NorthEast => (-1, 1),
                };

                curr_pos = (
                    (curr_pos.0 as i32 + row) as usize,
                    (curr_pos.1 as i32 + col) as usize,
                );
            }
        }

        // Masking
        let mask_number = 3u8;
        let mask_fn = get_mask_fn(mask_number);
        let size = self.size();
        for row in 0..size {
            for col in 0..size {
                if mask_fn(row, col) {
                    let cell = &mut self.cells[row * size + col];
                    if let Some(Type::Data) = cell.r#type {
                        cell.state = if cell.state == Some(State::One) {
                            Some(State::Zero)
                        } else {
                            Some(State::One)
                        };
                    }
                }
            }
        }

        // Format strips
        let format_poly = self.create_format_poly(mask_number);
        self.append_format_strip(&format_poly);
        //let mut curr_pos = (8i32, 0i32);
        //let mut i = 0;
        //while i < 7 {
        //    let bit = format_poly[i];
        //    let cell = &mut self.cells[curr_pos.0 as usize * self.size + curr_pos.1 as usize];
        //    if cell.r#type != Some(Type::Timing) {
        //        cell.state = match bit {
        //            0 => Some(State::Zero),
        //            1 => Some(State::One),
        //            _ => panic!("Should not happen"),
        //        };
        //
        //        i += 1;
        //    }
        //    curr_pos.1 += 1;
        //}
        //curr_pos = (8, 8);
        //while i < 15 {
        //    let bit = format_poly[i];
        //    let cell = &mut self.cells[curr_pos.0 as usize * self.size + curr_pos.1 as usize];
        //    if cell.r#type != Some(Type::Timing) {
        //        cell.state = match bit {
        //            0 => Some(State::Zero),
        //            1 => Some(State::One),
        //            _ => panic!("Should not happen"),
        //        };
        //
        //        i += 1;
        //    }
        //    curr_pos.0 -= 1;
        //}
        //
        //let mut curr_pos = (24, 8);
        //let mut i = 0;
        //while i < 7 {
        //    let bit = format_poly[i];
        //    let cell = &mut self.cells[curr_pos.0 as usize * self.size + curr_pos.1 as usize];
        //    if cell.r#type != Some(Type::Timing) {
        //        cell.state = match bit {
        //            0 => Some(State::Zero),
        //            1 => Some(State::One),
        //            _ => panic!("Should not happen"),
        //        };
        //
        //        i += 1;
        //    }
        //    curr_pos.0 -= 1;
        //}
        //curr_pos = (8, 17);
        //while i < 15 {
        //    let bit = format_poly[i];
        //    let cell = &mut self.cells[curr_pos.0 as usize * self.size + curr_pos.1 as usize];
        //    if cell.r#type != Some(Type::Timing) {
        //        cell.state = match bit {
        //            0 => Some(State::Zero),
        //            1 => Some(State::One),
        //            _ => panic!("Should not happen"),
        //        };
        //
        //        i += 1;
        //    }
        //    curr_pos.1 += 1;
        //}
        self
    }

    fn encode(&self) -> Vec<String> {
        let mut qr_data = QRData::new();
        let mut bits_used = 0;

        // Mode
        qr_data.mode = match self.params.encoding {
            EncodingType::Numeric => [0, 0, 0, 1],
            EncodingType::Alphanumeric => [0, 0, 1, 0],
            EncodingType::Byte => [0, 1, 0, 0],
            EncodingType::JapaneseKanji => [1, 0, 0, 0],
        };
        bits_used += 4;

        // Length
        let length = self.message.len() as u8;
        let length_bits = length_num_bits(&self.params);
        qr_data.length = Vec::with_capacity(length_bits);
        for i in (0..length_bits).rev() {
            let bit = (length >> i) & 1;
            qr_data.length.push(bit);
        }
        bits_used += qr_data.length.len();

        // Data
        qr_data.data = self.message.chars().map(|c| c as u8).collect();
        bits_used += self.message.len() * 8;

        // Bit padding
        let total_bits = 4 + qr_data.length.len();
        let bit_padding_size = (8 - (total_bits % 8)) % 8;
        qr_data.bit_padding = vec![0; bit_padding_size];
        bits_used += bit_padding_size;

        // Byte padding
        let byte_paddings = [0xEC, 0x11];
        let max_bits = max_bits(&self.params.version, &self.params.level);
        let byte_padding_size = (max_bits - bits_used) / 8;

        qr_data.byte_padding = Vec::with_capacity(byte_padding_size);
        while qr_data.byte_padding.len() < byte_padding_size {
            qr_data
                .byte_padding
                .push(byte_paddings[qr_data.byte_padding.len() % 2] as u8);
        }

        // Error correction
        let message_poly = self.create_message_poly(&qr_data);
        let codewords = get_num_ecc(&self.params.version, &self.params.level)
            + get_num_data(&self.params.version, &self.params.level);
        qr_data.error_correction = self.gf.get_ecc(&message_poly, codewords);

        // Remainder bits
        let remainder_bits = get_remainder_bits(&self.params.version);
        for _ in 0..remainder_bits {
            qr_data.remainder.push(0);
        }

        qr_data.get_repr()
    }

    fn create_format_poly(&self, mask_number: u8) -> Vec<u8> {
        let ec_num = get_ec_integer(&self.params.level);
        let mut format_poly = vec![0u8; 15];
        format_poly[0] = ec_num >> 1;
        format_poly[1] = ec_num & 1;
        format_poly[2] = mask_number >> 2;
        format_poly[3] = (mask_number >> 1) & 1;
        format_poly[4] = mask_number & 1;

        let format_div = [1, 0, 1, 0, 0, 1, 1, 0, 1, 1, 1];
        let rest = self.gf.poly_rest(&format_poly, &format_div);
        format_poly[5..].copy_from_slice(&rest);

        let format_mask = [1u8, 0, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 1, 0];
        let masked_format_poly: Vec<u8> = format_poly
            .iter()
            .enumerate()
            .map(|(idx, bit)| *bit ^ format_mask[idx])
            .collect();

        masked_format_poly
    }

    fn create_message_poly(&self, qr_data: &QRData) -> Vec<u8> {
        let mut bitstream = Vec::new();

        // Mode
        for bit in qr_data.mode.iter() {
            bitstream.push(*bit);
        }

        // Length
        for bit in qr_data.length.iter() {
            bitstream.push(*bit);
        }

        // Data
        for byte in qr_data.data.iter() {
            let mut temp = *byte;
            for _ in 0..8 {
                bitstream.push((temp >> 7) & 1); // MSB
                temp <<= 1;
            }
        }

        // Bit padding
        for bit in qr_data.bit_padding.iter() {
            bitstream.push(*bit);
        }

        // Byte padding
        for byte in qr_data.byte_padding.iter() {
            let mut temp = *byte;
            for _ in 0..8 {
                bitstream.push((temp >> 7) & 1);
                temp <<= 1;
            }
        }

        // Split into bytes
        let mut message_poly = Vec::new();
        for chunk in bitstream.chunks(8) {
            let mut byte = 0u8;
            for (i, bit) in chunk.iter().enumerate() {
                byte |= *bit << (7 - i); // combine into bytes
            }
            message_poly.push(byte);
        }

        message_poly
    }

    fn append_format_strip(&mut self, format_poly: &[u8]) {
        let mut process_bits = |curr_pos: &mut (i32, i32),
                                increment: (i32, i32),
                                range: std::ops::Range<usize>| {
            let format_poly_iter = &mut format_poly[range.start..].iter();
            for _i in range {
                let cell = &mut self.cells[curr_pos.0 as usize * self.size + curr_pos.1 as usize];
                if cell.r#type != Some(Type::Timing) {
                    if let Some(&bit) = format_poly_iter.next() {
                        cell.state = match bit {
                            0 => Some(State::Zero),
                            1 => Some(State::One),
                            _ => panic!("Should not happen"),
                        };
                    }
                }

                curr_pos.0 += increment.0;
                curr_pos.1 += increment.1;
            }
        };

        let regions = [
            ((8, 0), (0, 1), 0..8),
            ((8, 8), (-1, 0), 7..16),
            ((24, 8), (-1, 0), 0..7),
            ((8, 17), (0, 1), 7..15),
        ];

        for (mut curr_pos, increment, range) in regions.iter() {
            process_bits(&mut curr_pos, *increment, range.clone());
        }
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
            cell.dir = Some(Direction::SouthEast);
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
//#[test]
//fn message_pipeline_correctly_encodes_message() {
//    let msg = "messag.e@";
//    let levels = [Level::L, Level::M, Level::Q, Level::H];
//    let results: Vec<Vec<u8>> = vec![
//        vec![
//            4, 9, 109, 101, 115, 115, 97, 103, 46, 101, 64, 0, 236, 17, 236, 17, 236, 17, 236,
//            17, 236, 17, 236, 17, 236, 17, 236, 17, 236, 17, 236, 17,
//        ],
//        vec![
//            4, 9, 109, 101, 115, 115, 97, 103, 46, 101, 64, 0, 236, 17, 236, 17, 236, 17, 236,
//            17, 236, 17, 236, 17, 236, 17,
//        ],
//        vec![
//            4, 9, 109, 101, 115, 115, 97, 103, 46, 101, 64, 0, 236, 17, 236, 17, 236, 17, 236,
//            17,
//        ],
//        vec![4, 9, 109, 101, 115, 115, 97, 103, 46, 101, 64, 0, 236, 17],
//    ];
//
//    //for i in 0..levels.len() {
//    //    assert_eq!(result, results[i]);
//    //}
//}
