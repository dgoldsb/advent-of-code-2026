use crate::days_module::day::Day;
use regex::Regex;
use std::collections::{HashSet, VecDeque};
use std::sync::LazyLock;

pub struct Day05 {}

static ADD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[(\d+)]$").unwrap());
static BACKSPACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[bksp]$").unwrap());
static DIVIDE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[/(\d+)]$").unwrap());
static MULTIPLY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[\*(\d+)]$").unwrap());
static OCT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[oct]$").unwrap());
static REPLACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[(\d+)->(\d+)]$").unwrap());

fn apply_operation(operation: &str, number: usize) -> usize {
    if let Some(c) = ADD.captures(operation) {
        let s = number.to_string();
        let extended = s + c.get(1).unwrap().as_str();
        extended.parse::<usize>().unwrap()
    } else if BACKSPACE.is_match(operation) {
        let s = number.to_string();
        s[..s.len() - 1].parse::<usize>().unwrap_or(0)
    } else if let Some(c) = DIVIDE.captures(operation) {
        number / c[1].parse::<usize>().unwrap()
    } else if let Some(c) = MULTIPLY.captures(operation) {
        number * c[1].parse::<usize>().unwrap()
    } else if OCT.is_match(operation) {
        format!("{number:o}").parse::<usize>().unwrap()
    } else if let Some(c) = REPLACE.captures(operation) {
        let s = number.to_string();
        s.replace(c.get(1).unwrap().as_str(), c.get(2).unwrap().as_str())
            .parse::<usize>()
            .unwrap()
    } else {
        panic!("Unknown operation {}", operation);
    }
}

fn find_all(input: &String, limit: bool) -> usize {
    let operations = input.split_whitespace().collect::<Vec<_>>();

    let mut queue: VecDeque<(usize, usize)> = VecDeque::new();
    queue.push_back((0, 0));
    let mut visited = HashSet::new();

    while !queue.is_empty() {
        let (current, iteration) = queue.pop_front().unwrap();

        for &operation in &operations {
            let new = apply_operation(operation, current);
            let new_iteration = iteration + 1;

            // If over 4 digits, do not add.
            if new.to_string().len() > 4 {
                continue;
            }

            // If visited, do not add.
            if visited.contains(&new) {
                continue;
            }

            visited.insert(new);

            // Only if limited, skip add to queue.
            if limit && new_iteration == 3 {
                continue;
            }

            queue.push_back((new, new_iteration));
        }
    }
    visited.iter().sum()
}

impl Day for Day05 {
    fn get_id(&self) -> String {
        "day_05".to_string()
    }

    fn get_index(&self) -> u8 {
        5
    }

    fn part_a(&self, input: &String) -> String {
        find_all(input, true).to_string()
    }

    fn part_b(&self, input: &String) -> String {
        find_all(input, false).to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_a() -> Result<(), String> {
        Day05 {}.test_day_part(&'a')
    }

    #[test]
    fn test_day_b() -> Result<(), String> {
        Day05 {}.test_day_part(&'b')
    }
}
