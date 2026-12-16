use crate::grid::cell::Cell;
use crate::grid::grid_index::{Direction, GridIndex};
use std::cell::RefCell;
use std::fmt::Display;
use std::rc::Rc;
use std::str::FromStr;

/// A grid of shared, mutable cells, with `x` as the row and `y` as the column.
///
/// Every slot is allocated up front and starts empty (`None`), so cells can be
/// added in any order, for example starting at the corners and growing inwards.
pub struct MutableGrid<T = char> {
    cells: Vec<Option<Rc<RefCell<Cell<T>>>>>,
    pub dimensions: (isize, isize),
}

impl<T> MutableGrid<T> {
    /// An empty grid of `rows` by `cols`, with no cells filled yet.
    pub fn new(rows: isize, cols: isize) -> Self {
        assert!(rows >= 0 && cols >= 0, "dimensions must be non-negative");
        Self {
            cells: vec![None; (rows * cols) as usize],
            dimensions: (rows, cols),
        }
    }

    pub fn in_bounds(&self, index: &GridIndex) -> bool {
        (0..self.dimensions.0).contains(&index.x) && (0..self.dimensions.1).contains(&index.y)
    }

    fn vec_index(&self, index: &GridIndex) -> Option<usize> {
        self.in_bounds(index)
            .then(|| (index.x * self.dimensions.1 + index.y) as usize)
    }

    /// Places `value` at `index`, replacing any existing cell. Panics when out of bounds.
    pub fn set_cell(&mut self, index: GridIndex, value: T) -> Rc<RefCell<Cell<T>>> {
        self.add_cell(Cell { index, value })
    }

    /// Places `cell` at its own index, replacing any existing cell. Panics when out of bounds.
    pub fn add_cell(&mut self, cell: Cell<T>) -> Rc<RefCell<Cell<T>>> {
        let i = match self.vec_index(&cell.index) {
            Some(i) => i,
            None => panic!(
                "{:?} is outside a grid of {:?}",
                cell.index, self.dimensions
            ),
        };
        let cell = Rc::new(RefCell::new(cell));
        self.cells[i] = Some(Rc::clone(&cell));
        cell
    }

    /// Whether a cell has been placed at `index`. False when out of bounds.
    pub fn is_filled(&self, index: &GridIndex) -> bool {
        self.get_cell(index).is_some()
    }

    pub fn filled_count(&self) -> usize {
        self.cells.iter().filter(|c| c.is_some()).count()
    }

    pub fn is_complete(&self) -> bool {
        self.cells.iter().all(|c| c.is_some())
    }

    /// Top-left, top-right, bottom-left, bottom-right.
    pub fn corners(&self) -> [GridIndex; 4] {
        let (r, c) = (self.dimensions.0 - 1, self.dimensions.1 - 1);
        [
            GridIndex { x: 0, y: 0 },
            GridIndex { x: 0, y: c },
            GridIndex { x: r, y: 0 },
            GridIndex { x: r, y: c },
        ]
    }

    /// The filled cells, in row-major order.
    pub fn iter(&self) -> impl Iterator<Item = Rc<RefCell<Cell<T>>>> + '_ {
        self.cells.iter().flatten().cloned()
    }

    /// The cell at `index`, or `None` when it is out of bounds or not filled yet.
    pub fn get_cell(&self, index: &GridIndex) -> Option<Rc<RefCell<Cell<T>>>> {
        self.vec_index(index).and_then(|i| self.cells[i].clone())
    }

    pub fn get_cell_by_index(&self, index: &(isize, isize)) -> Option<Rc<RefCell<Cell<T>>>> {
        self.get_cell(&GridIndex {
            x: index.0,
            y: index.1,
        })
    }

    pub fn move_from_cell(
        &self,
        index: &GridIndex,
        direction: &Direction,
    ) -> Option<Rc<RefCell<Cell<T>>>> {
        match direction {
            Direction::UP => self.get_cell_by_index(&(index.x - 1, index.y)),
            Direction::DOWN => self.get_cell_by_index(&(index.x + 1, index.y)),
            Direction::RIGHT => self.get_cell_by_index(&(index.x, index.y + 1)),
            Direction::LEFT => self.get_cell_by_index(&(index.x, index.y - 1)),
        }
    }
}

impl<T: PartialEq> MutableGrid<T> {
    pub fn find_index(&self, value: &T) -> Result<GridIndex, ()> {
        self.iter()
            .find(|cell| cell.borrow().value == *value)
            .map(|cell| cell.borrow().index)
            .ok_or(())
    }
}

impl<T: Display> MutableGrid<T> {
    /// Renders the grid, with `?` for unfilled cells. Multi-character values are
    /// right-aligned and separated by spaces.
    pub fn render(&self) -> String {
        let (rows, cols) = self.dimensions;
        let values: Vec<String> = self
            .cells
            .iter()
            .map(|c| match c {
                Some(cell) => cell.borrow().value.to_string(),
                None => "?".to_string(),
            })
            .collect();
        let width = values.iter().map(|v| v.chars().count()).max().unwrap_or(1);
        let separator = if width > 1 { " " } else { "" };

        let mut output = String::new();
        for row in 0..rows {
            let start = (row * cols) as usize;
            let line: Vec<String> = values[start..start + cols as usize]
                .iter()
                .map(|v| format!("{:>width$}", v, width = width))
                .collect();
            output.push_str(&line.join(separator));
            output.push('\n');
        }
        output
    }

    pub fn print(&self) {
        print!("{}", self.render());
    }
}

impl FromStr for MutableGrid<char> {
    type Err = ();

    fn from_str(input: &str) -> Result<MutableGrid<char>, Self::Err> {
        let lines: Vec<&str> = input.lines().collect();
        let rows = lines.len() as isize;
        let cols = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as isize;

        let mut grid = MutableGrid::new(rows, cols);
        for (x, line) in lines.iter().enumerate() {
            for (y, value) in line.chars().enumerate() {
                grid.set_cell(
                    GridIndex {
                        x: x as isize,
                        y: y as isize,
                    },
                    value,
                );
            }
        }
        Ok(grid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    #[test]
    fn parses_and_renders_char_grid() {
        let grid: MutableGrid = "ab\ncd".parse().unwrap();
        assert_eq!(grid.dimensions, (2, 2));
        assert_eq!(grid.get_cell_by_index(&(1, 0)).unwrap().borrow().value, 'c');
        assert_eq!(grid.render(), "ab\ncd\n");
    }

    #[test]
    fn out_of_order_placement_is_looked_up_correctly() {
        let mut grid: MutableGrid<usize> = MutableGrid::new(3, 4);
        for (i, corner) in grid.corners().into_iter().enumerate() {
            grid.set_cell(corner, 100 + i);
        }
        assert_eq!(grid.filled_count(), 4);
        assert_eq!(grid.get_cell_by_index(&(2, 3)).unwrap().borrow().value, 103);
        assert!(!grid.is_filled(&GridIndex { x: 1, y: 1 }));
        assert!(!grid.is_filled(&GridIndex { x: -1, y: 0 }));
        assert_eq!(grid.find_index(&101), Ok(GridIndex { x: 0, y: 3 }));
        assert_eq!(grid.render(), "100   ?   ? 101\n  ?   ?   ?   ?\n102   ?   ? 103\n");
    }

    #[test]
    fn grows_from_corners_until_complete() {
        let mut grid: MutableGrid<usize> = MutableGrid::new(5, 7);
        let mut frontier: VecDeque<GridIndex> = grid.corners().into_iter().collect();
        let mut step = 0;

        while let Some(index) = frontier.pop_front() {
            if grid.is_filled(&index) {
                continue;
            }
            grid.set_cell(index, step);
            step += 1;
            for next in index.neumann_neighborhood() {
                if grid.in_bounds(&next) && !grid.is_filled(&next) {
                    frontier.push_back(next);
                }
            }
        }

        assert!(grid.is_complete());
        assert_eq!(step, 35);
    }
}
