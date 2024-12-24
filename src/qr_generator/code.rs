use core::panic;

use crate::qr_generator::cell::{Cell, Direction, State, Type};

#[derive(Debug, Clone)]
pub enum Version {
    Version1,
    Version2,
    Version3,
    Version4,
    Version10,
    Version25,
    Version40,
}

pub struct Code {
    message: String,
    version: Version,
    size: u32,
    cells: Vec<Cell>,
}

enum Place {
    TopLeft,
    TopRight,
    BottomLeft,
}

impl Code {
    pub fn new(version: String, message: String) -> Code {
        let (version, size) = match version.as_str() {
            "1" => (Version::Version1, 21),
            "2" => (Version::Version2, 25),
            "3" => (Version::Version3, 29),
            "4" => (Version::Version4, 33),
            "10" => (Version::Version10, 57),
            "25" => (Version::Version25, 117),
            "40" => (Version::Version40, 177),
            _ => panic!("Shouldn't happen"),
        };
        Code {
            message,
            version,
            size,
            cells: vec![Cell::new(); size as usize * size as usize],
        }
    }

    pub fn fill_constants(&mut self) {
        match self.version {
            Version::Version2 => self.fill_version2(),
            _ => panic!("Shouldn't happen"),
        }
    }

    pub fn get_message_bytes(&self) -> Vec<String> {
        let bytes: Vec<String> = self
            .message
            .bytes()
            .map(|byte| format!("{:08b}", byte))
            .collect();
        bytes
    }

    fn fill_version2(&mut self) {
        self.create_big_square((0, 0), Place::TopLeft);
        self.create_big_square((0, 18), Place::TopRight);
        self.create_big_square((18, 0), Place::BottomLeft);

        // Orientation square
        self.create_small_square((16, 16));

        // Timing strips
        let (v_start, h_start) = ((8, 6), (6, 8));
        for i in 0..=8 {
            let state = match i % 2 {
                0 => State::Black,
                1 => State::White,
                _ => panic!("Shouldn't happen"),
            };

            let cell_v: &mut Cell =
                &mut self.cells[(v_start.0 + i) * self.size as usize + v_start.1];
            cell_v.r#type = Type::Constant;
            cell_v.dir = None;
            cell_v.state = state.clone();

            let cell_h: &mut Cell = &mut self.cells[h_start.0 * self.size as usize + h_start.1 + i];
            cell_h.r#type = Type::Constant;
            cell_h.dir = None;
            cell_h.state = state.clone();
        }

        // Single black pixel

        // Format strips
    }

    fn create_big_square(&mut self, start: (usize, usize), place: Place) {
        for r in 0..7 {
            for c in 0..7 {
                let cell: &mut Cell =
                    &mut self.cells[(r + start.0) * self.size as usize + (c + start.1)];
                cell.r#type = Type::Constant;
                cell.dir = None;
                // Transform pos so that (0,0) is at center
                let (r_t, c_t) = ((r as isize - 3).abs(), (c as isize - 3).abs());
                cell.state = if (r_t == 2 || c_t == 2) && r_t < 3 && c_t < 3 {
                    State::White
                } else {
                    State::Black
                };
            }
        }

        // White border pointing inward after square
        let (x, y) = start;
        let (v_start, h_start) = match place {
            Place::TopLeft => ((x, y + 7), (x + 7, y)),
            Place::TopRight => ((x, y - 1), (x + 7, y - 1)),
            Place::BottomLeft => ((x - 1, y + 7), (x - 1, y)),
        };

        for i in 0..=7 {
            // Vertical strip
            let cell_v: &mut Cell =
                &mut self.cells[(v_start.0 + i) * self.size as usize + v_start.1];
            cell_v.r#type = Type::Constant;
            cell_v.dir = None;
            cell_v.state = State::White;

            // Horizontal strip
            let cell_h: &mut Cell = &mut self.cells[h_start.0 * self.size as usize + h_start.1 + i];
            cell_h.r#type = Type::Constant;
            cell_h.dir = None;
            cell_h.state = State::White;
        }
    }

    fn create_small_square(&mut self, start: (usize, usize)) {
        for r in 0..5 {
            for c in 0..5 {
                let cell: &mut Cell =
                    &mut self.cells[(r + start.0) * self.size as usize + (c + start.1)];
                cell.r#type = Type::Constant;
                cell.dir = None;

                // Transform pos so that (0,0) is at center
                let (r_t, c_t) = ((r as isize - 2).abs(), (c as isize - 2).abs());
                cell.state = if r_t < 2 && c_t < 2 && r_t + c_t != 0 {
                    State::White
                } else {
                    State::Black
                };
            }
        }
    }

    pub fn size(&self) -> &u32 {
        &self.size
    }

    pub fn state_at(&self, pos: (u32, u32)) -> &State {
        &self.cells[pos.0 as usize * *self.size() as usize + pos.1 as usize].state
    }
}
