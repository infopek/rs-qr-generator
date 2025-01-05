#[derive(Debug, Clone)]
pub enum Direction {
    North,
    NorthEast,
    NorthWest,
    South,
    SouthEast,
    SouthWest,
    West,
    East,
    Custom(i32, i32),
}

#[derive(Debug, Clone, PartialEq)]
pub enum State {
    One,
    Zero,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    Constant,
    Format,
    Timing,
    Data,
    FixedData,
}
#[derive(Debug, Clone)]
pub struct Cell {
    pub dir: Option<Direction>,
    pub state: Option<State>,
    pub r#type: Option<Type>,
}

impl Cell {
    pub fn new() -> Cell {
        Cell {
            dir: None,
            state: None,
            r#type: None,
        }
    }
}

impl Default for Cell {
    fn default() -> Self {
        Cell::new()
    }
}
