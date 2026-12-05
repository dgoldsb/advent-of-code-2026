use crate::days_module::day::Day;
use std::collections::HashMap;

pub struct Day01 {}

impl Day for Day01 {
    fn get_id(&self) -> String {
        "day_01".to_string()
    }

    fn get_index(&self) -> u8 {
        1
    }

    fn part_a(&self, input: &String) -> String {
        // Parse input.
        let identifiers = input
            .split("\n")
            .map(|line| line.parse::<usize>().unwrap())
            .collect::<Vec<usize>>();

        // Count frequency of each input.
        let mut counts = HashMap::new();
        for identifier in identifiers {
            *counts.entry(identifier).or_insert(0) += 1;
        }

        // Parse counts to sortable data structure.
        let mut sortable_counts = Vec::from_iter(counts.iter());
        sortable_counts.sort_by(|a, b| b.1.cmp(&a.1));

        // Multiply the last 3 values.
        let answer = sortable_counts[0].0 * sortable_counts[1].0 * sortable_counts[2].0;
        answer.to_string()
    }

    fn part_b(&self, input: &String) -> String {
        // Parse input.
        let identifiers = input
            .split("\n")
            .map(|line| line.parse::<usize>().unwrap())
            .collect::<Vec<usize>>();

        // Count frequency of each input.
        let mut counts = HashMap::new();
        for identifier in identifiers {
            *counts.entry(identifier).or_insert(0) += 1;
        }

        // Parse counts to sortable data structure.
        let mut sortable_counts = Vec::from_iter(counts.iter());
        sortable_counts.sort_by(|a, b| b.1.cmp(&a.1));
        sortable_counts.reverse();

        // Multiply the last 3 values.
        let answer = sortable_counts[0].0 * sortable_counts[1].0 * sortable_counts[2].0;
        answer.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_a() -> Result<(), String> {
        Day01 {}.test_day_part(&'a')
    }

    #[test]
    fn test_day_b() -> Result<(), String> {
        Day01 {}.test_day_part(&'b')
    }
}
