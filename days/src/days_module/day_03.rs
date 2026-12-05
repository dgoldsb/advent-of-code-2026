use crate::days_module::day::Day;
use helpers::grid::grid::Grid;
use helpers::grid::grid_index::GridIndex;
use std::collections::HashSet;
use std::str::FromStr;

pub struct Day03 {}

impl Day for Day03 {
    fn get_id(&self) -> String {
        "day_03".to_string()
    }

    fn get_index(&self) -> u8 {
        3
    }

    fn part_a(&self, input: &String) -> String {
        let grid = Grid::from_str(input).unwrap();
        let coordinates_set = grid
            .iter()
            .filter(|c| c.value == '#')
            .map(|c| c.index)
            .collect::<HashSet<GridIndex>>();

        let mut square_count = 0;

        // For each pair, check if set.
        for first in coordinates_set.iter() {
            for second in coordinates_set.iter() {
                if first == second {
                    continue;
                }

                // Avoid double counting.
                if first.x > second.x {
                    continue;
                }

                // Look for an existing edge only.
                if first.y != second.y {
                    continue;
                }

                // Deltas are guaranteed positive.
                let x_delta = second.x - first.x;

                let third = GridIndex {
                    x: first.x,
                    y: first.y + x_delta,
                };
                let fourth = GridIndex {
                    x: second.x,
                    y: second.y + x_delta,
                };

                if coordinates_set.contains(&third) && coordinates_set.contains(&fourth) {
                    square_count += 1;
                }
            }
        }

        square_count.to_string()
    }

    fn part_b(&self, input: &String) -> String {
        let grid = Grid::from_str(input).unwrap();
        let coordinates_set = grid
            .iter()
            .filter(|c| c.value == '#')
            .map(|c| c.index)
            .collect::<HashSet<GridIndex>>();

        let mut square_count = 0;

        // For each pair, check if set.
        for first in coordinates_set.iter() {
            for second in coordinates_set.iter() {
                if first == second {
                    continue;
                }

                // Avoid double counting.
                if first.x > second.x {
                    continue;
                }

                // Avoid double counting.
                if first.y > second.y {
                    continue;
                }

                // Deltas are guaranteed positive.
                let x_delta = second.x - first.x;
                let y_delta = second.y - first.y;

                // Avoid double counting.
                if x_delta == 0 {
                    continue;
                }

                let third = GridIndex {
                    x: first.x - y_delta,
                    y: first.y + x_delta,
                };
                let fourth = GridIndex {
                    x: second.x - y_delta,
                    y: second.y + x_delta,
                };

                if coordinates_set.contains(&third) && coordinates_set.contains(&fourth) {
                    square_count += 1;
                }
            }
        }

        square_count.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_a() -> Result<(), String> {
        Day03 {}.test_day_part(&'a')
    }

    #[test]
    fn test_day_b() -> Result<(), String> {
        Day03 {}.test_day_part(&'b')
    }
}
