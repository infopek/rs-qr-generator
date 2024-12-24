#[derive(Debug, Clone)]
pub enum Direction {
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
pub enum State {
    Nothing,
    Black,
    White,
}

#[derive(Debug, Clone)]
pub enum Type {
    Undefined,
    Constant,
    Data,
}
#[derive(Debug, Clone)]
pub struct Cell {
    pub dir: Option<Direction>,
    pub state: State,
    pub r#type: Type,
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

impl Default for Cell {
    fn default() -> Self {
        Cell::new()
    }
}
