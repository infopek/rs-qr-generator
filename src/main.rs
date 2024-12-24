use core::panic;

use clap::Parser;

#[derive(Parser, Debug)]
struct Args {
    #[arg(short, long)]
    message: String,

    #[arg(short, long, value_parser = clap::builder::PossibleValuesParser::new(["1", "2", "3", "4", "10", "25", "40"]))]
    version: String,
}

fn main() {
    // Parse args
    let args = Args::parse();
    let msg = args.message;
    let ver = args.version;
    println!(
        "Should produce a Version {} QR code, containing the message {}",
        ver, msg
    );

    // Get message bytes
    let bytes: Vec<String> = msg.bytes().map(|byte| format!("{:08b}", byte)).collect();

    let version = match ver.as_str() {
        "1" => Version::Version1,
        "2" => Version::Version2,
        "3" => Version::Version3,
        "4" => Version::Version4,
        "10" => Version::Version10,
        "25" => Version::Version25,
        "40" => Version::Version40,
        _ => panic!("Shouldn't happen"),
    };
    let mut code = Code::new(version);
    code.fill_constants();
    println!("{}", code);
}

#[derive(Debug, Clone)]
enum Direction {
    North,
    NorthEast,
    NorthWest,
    South,
    SoutEast,
    SouthWest,
    West,
    East,
}

#[derive(Debug, Clone)]
enum State {
    Nothing,
    Black,
    White,
}

#[derive(Debug, Clone)]
enum Type {
    Undefined,
    Constant,
    Data,
}

#[derive(Debug, Clone)]
enum Version {
    Version1,
    Version2,
    Version3,
    Version4,
    Version10,
    Version25,
    Version40,
}

#[derive(Debug, Clone)]
struct Cell {
    dir: Option<Direction>,
    state: State,
    r#type: Type,
}

impl Cell {
    pub fn new() -> Cell {
        Cell {
            dir: None,
            state: State::Nothing,
            r#type: Type::Undefined,
        }
    }
}

struct Code {
    version: Version,
    size: usize,
    cells: Vec<Cell>,
}

impl Code {
    pub fn new(version: Version) -> Code {
        let size = match version {
            Version::Version1 => 21,
            Version::Version2 => 25,
            Version::Version3 => 29,
            Version::Version4 => 33,
            Version::Version10 => 57,
            Version::Version25 => 117,
            Version::Version40 => 177,
        };
        Code {
            version,
            size,
            cells: vec![Cell::new(); size * size],
        }
    }

    pub fn fill_constants(&mut self) {
        match self.version {
            Version::Version2 => self.fill_version2(),
            _ => panic!("Shouldn't happen"),
        }
    }

    fn fill_version2(&mut self) {
        // Upper left square
        self.create_big_square((0, 0));

        // Upper right square
        self.create_big_square((18, 0));

        // Bottom left square
        self.create_big_square((0, 18));

        // Orientation square
        self.create_small_square((16, 16));

        // Timing strips

        // Single black pixel

        // Format strips
    }

    fn create_big_square(&mut self, start: (usize, usize)) {
        for r in 0..7 {
            for c in 0..7 {
                let cell: &mut Cell = &mut self.cells[(r + start.0) * self.size + (c + start.1)];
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
    }

    fn create_small_square(&mut self, start: (usize, usize)) {
        for r in 0..5 {
            for c in 0..5 {
                let cell: &mut Cell = &mut self.cells[(r + start.0) * self.size + (c + start.1)];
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
}

impl std::fmt::Display for Code {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for r in 0..self.size {
            for c in 0..self.size {
                let color_str = match self.cells[r * self.size + c].state {
                    State::Nothing => "□ ",
                    State::Black => "■ ",
                    State::White => "▣ ",
                };
                write!(f, "{color_str}")?;
            }
            writeln!(f)?;
        }

        Ok(())
    }
}
