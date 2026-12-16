use crate::days_module::day::Day;
use helpers::grid::cell::Cell;
use helpers::grid::grid_index::{Direction, GridIndex};
use helpers::grid::mutable_grid::MutableGrid;
use std::cell::RefCell;
use std::rc::Rc;
use std::str::FromStr;

pub struct Day09 {}

impl Day for Day09 {
    fn get_id(&self) -> String {
        "day_09".to_string()
    }

    fn get_index(&self) -> u8 {
        9
    }

    fn part_a(&self, input: &String) -> String {
        let grid = MutableGrid::from_str(input).unwrap();
        let dead_end = Rc::new(RefCell::new(Cell {
            index: GridIndex { x: 0, y: 0 },
            value: '#',
        }));

        let mut mutated_in_loop = true;
        while mutated_in_loop {
            mutated_in_loop = false;

            for cell in grid.iter() {
                if cell.borrow().value == '.' {
                    // Determine the forced connections, because no T.
                    let connects_left = ['L', 'F', '-'].contains(
                        &grid
                            .move_from_cell(&cell.borrow().index, &Direction::LEFT)
                            .unwrap_or(Rc::clone(&dead_end))
                            .borrow()
                            .value,
                    );
                    let connects_right = ['J', '7', '-'].contains(
                        &grid
                            .move_from_cell(&cell.borrow().index, &Direction::RIGHT)
                            .unwrap_or(Rc::clone(&dead_end))
                            .borrow()
                            .value,
                    );
                    let connects_up = ['F', '7', '|'].contains(
                        &grid
                            .move_from_cell(&cell.borrow().index, &Direction::UP)
                            .unwrap_or(Rc::clone(&dead_end))
                            .borrow()
                            .value,
                    );
                    let connects_down = ['L', '|', 'J'].contains(
                        &grid
                            .move_from_cell(&cell.borrow().index, &Direction::DOWN)
                            .unwrap_or(Rc::clone(&dead_end))
                            .borrow()
                            .value,
                    );

                    // Check if this connects
                    let mut new_value = None;
                    if connects_left && connects_right && !connects_up && !connects_down {
                        new_value = Some('-');
                    } else if !connects_left && !connects_right && connects_up && connects_down {
                        new_value = Some('|');
                    } else if connects_left && !connects_right && connects_up && !connects_down {
                        new_value = Some('J');
                    } else if !connects_left && connects_right && connects_up && !connects_down {
                        new_value = Some('L');
                    } else if !connects_left && connects_right && !connects_up && connects_down {
                        new_value = Some('F');
                    } else if connects_left && !connects_right && !connects_up && connects_down {
                        new_value = Some('7');
                    }

                    if let Some(v) = new_value {
                        // If success, fill it in!
                        cell.borrow_mut().value = v;
                        mutated_in_loop = true;
                        continue;
                    }

                    let value = grid
                        .move_from_cell(&cell.borrow().index, &Direction::LEFT)
                        .unwrap_or(Rc::clone(&dead_end))
                        .borrow()
                        .value;

                    // Determine the forced connections, because of obstructions.
                    let obstructs_left = ['#', '|', 'J', '7'].contains(
                        &grid
                            .move_from_cell(&cell.borrow().index, &Direction::LEFT)
                            .unwrap_or(Rc::clone(&dead_end))
                            .borrow()
                            .value,
                    );
                    let obstructs_right = ['#', '|', 'F', 'L'].contains(
                        &grid
                            .move_from_cell(&cell.borrow().index, &Direction::RIGHT)
                            .unwrap_or(Rc::clone(&dead_end))
                            .borrow()
                            .value,
                    );
                    let obstructs_up = ['#', 'L', 'J', '-'].contains(
                        &grid
                            .move_from_cell(&cell.borrow().index, &Direction::UP)
                            .unwrap_or(Rc::clone(&dead_end))
                            .borrow()
                            .value,
                    );
                    let obstructs_down = ['#', '7', 'F', '-'].contains(
                        &grid
                            .move_from_cell(&cell.borrow().index, &Direction::DOWN)
                            .unwrap_or(Rc::clone(&dead_end))
                            .borrow()
                            .value,
                    );

                    // Check if this obstructs.
                    let mut new_value = None;
                    if obstructs_left && obstructs_right && !obstructs_up && !obstructs_down {
                        new_value = Some('|');
                    } else if !obstructs_left && !obstructs_right && obstructs_up && obstructs_down
                    {
                        new_value = Some('-');
                    } else if obstructs_left && !obstructs_right && obstructs_up && !obstructs_down
                    {
                        new_value = Some('F');
                    } else if !obstructs_left && obstructs_right && obstructs_up && !obstructs_down
                    {
                        new_value = Some('7');
                    } else if !obstructs_left && obstructs_right && !obstructs_up && obstructs_down
                    {
                        new_value = Some('J');
                    } else if obstructs_left && !obstructs_right && !obstructs_up && obstructs_down
                    {
                        new_value = Some('L');
                    }

                    if let Some(v) = new_value {
                        // If success, fill it in!
                        cell.borrow_mut().value = v;
                        mutated_in_loop = true;
                    }
                }
            }
        }

        grid
            .iter()
            .map(|c| match c.borrow().value {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            } * (1 + 1000 * c.borrow().index.y + 1 * c.borrow().index.x))
            .sum::<isize>()
            .to_string()
    }

    fn part_b(&self, _input: &String) -> String {
        "".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_a() -> Result<(), String> {
        Day09 {}.test_day_part(&'a')
    }

    #[test]
    fn test_day_b() -> Result<(), String> {
        Day09 {}.test_day_part(&'b')
    }
}
