use crate::days_module::day::Day;
use std::collections::HashMap;

pub struct Day04 {}

fn test_instructions(input: &str, template_length: &usize) -> bool {
    let chars = input.chars().collect::<Vec<char>>();
    let mut template_wildcards = HashMap::new();

    for i in 1..input.len() {
        let template_index = i % template_length;

        // Check wildcards first.
        if chars[i] == '?' {
            continue;
        }

        // If we have already needed a different character for this '?', fail.
        if chars[template_index] == '?' {
            if template_wildcards.get(&template_index).unwrap_or(&chars[i]) != &chars[i] {
                return false;
            }
            template_wildcards.insert(template_index, chars[i]);
            continue;
        }

        // If there is a mismatch, fail.
        if chars[i] != chars[template_index] {
            return false;
        }
    }
    true
}

fn count_instructions(input: &str) -> usize {
    for i in 1..input.len() {
        if test_instructions(input, &i) {
            return i;
        }
    }
    input.len()
}

impl Day for Day04 {
    fn get_id(&self) -> String {
        "day_04".to_string()
    }

    fn get_index(&self) -> u8 {
        4
    }

    fn part_a(&self, input: &String) -> String {
        input
            .split("\n")
            .map(|l| count_instructions(l))
            .sum::<usize>()
            .to_string()
    }

    fn part_b(&self, input: &String) -> String {
        count_instructions(input.replace('\n', "").as_str()).to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_a() -> Result<(), String> {
        Day04 {}.test_day_part(&'a')
    }

    #[test]
    fn test_day_b() -> Result<(), String> {
        Day04 {}.test_day_part(&'b')
    }
}
