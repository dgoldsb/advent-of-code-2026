use std::collections::HashMap;
use crate::days_module::day::Day;

pub struct Day02 {}

fn find_distance(input: &String) -> String {
    let mut distance_travelled = 0;
    let mut index = 0;
    let char_to_index_map = HashMap::from(
        [
            ('r', 0),
            ('o', 1),
            ('y', 2),
            ('g', 3),
            ('b', 4),
            ('v', 5),
        ]
    );

    for c in input.chars() {
        let new_index = char_to_index_map[&c];
        if new_index == index {
            distance_travelled += 6;
        } else {
            distance_travelled += (6 + new_index - index) % 6;
            index = new_index;
        }
    }

    distance_travelled.to_string()
}

impl Day for Day02 {
    fn get_id(&self) -> String {
        "day_02".to_string()
    }

    fn get_index(&self) -> u8 {
        2
    }

    fn part_a(&self, input: &String) -> String {
        find_distance(input)
    }

    fn part_b(&self, input: &String) -> String {
        let char_to_index_map = HashMap::from(
            [
                ('r', 0),
                ('o', 5),
                ('y', 4),
                ('g', 3),
                ('b', 2),
                ('v', 1),
            ]
        );
        let mut chars = input.chars().collect::<Vec<char>>();
        chars.sort_by(|a, b| char_to_index_map[a].cmp(&char_to_index_map[b]));
        let rearranged_input = chars.iter().collect::<String>();
        find_distance(&rearranged_input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_a() -> Result<(), String> {
        Day02 {}.test_day_part(&'a')
    }

    #[test]
    fn test_day_b() -> Result<(), String> {
        Day02 {}.test_day_part(&'b')
    }
}
