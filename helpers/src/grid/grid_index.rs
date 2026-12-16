/// A grid position, with `x` as the row and `y` as the column.
#[derive(Copy, Clone, Debug, Eq, Hash, PartialEq, Ord, PartialOrd)]
pub struct GridIndex {
    pub x: isize,
    pub y: isize,
}

impl GridIndex {
    /// The 8 surrounding positions, in reading order (deterministic).
    pub fn moore_neighborhood(&self) -> [GridIndex; 8] {
        let (x, y) = (self.x, self.y);
        [
            GridIndex { x: x - 1, y: y - 1 },
            GridIndex { x: x - 1, y },
            GridIndex { x: x - 1, y: y + 1 },
            GridIndex { x, y: y - 1 },
            GridIndex { x, y: y + 1 },
            GridIndex { x: x + 1, y: y - 1 },
            GridIndex { x: x + 1, y },
            GridIndex { x: x + 1, y: y + 1 },
        ]
    }

    /// The 4 orthogonal positions, in the order up, right, down, left (deterministic).
    pub fn neumann_neighborhood(&self) -> [GridIndex; 4] {
        let (x, y) = (self.x, self.y);
        [
            GridIndex { x: x - 1, y },
            GridIndex { x, y: y + 1 },
            GridIndex { x: x + 1, y },
            GridIndex { x, y: y - 1 },
        ]
    }
}

#[derive(Copy, Clone, Debug, Eq, Hash, PartialEq, Ord, PartialOrd)]
pub enum Direction {
    UP,
    DOWN,
    RIGHT,
    LEFT,
}
