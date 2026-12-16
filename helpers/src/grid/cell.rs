use crate::grid::grid_index::GridIndex;

/// A value at a position in a grid. Defaults to `char` cells, as parsed from puzzle input.
#[derive(Clone, Debug)]
pub struct Cell<T = char> {
    pub index: GridIndex,
    pub value: T,
}

impl<T: PartialEq> Cell<T> {
    pub fn is(&self, reference: T) -> bool {
        self.value == reference
    }
}

impl Cell<char> {
    pub fn is_symbol(&self) -> bool {
        // `.` is used in AoC for empty space, typically.
        self.value != '.' && !self.value.is_digit(10) && !self.value.is_alphabetic()
    }

    pub fn is_digit(&self) -> bool {
        self.value.is_digit(10)
    }
}
