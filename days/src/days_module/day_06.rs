use crate::days_module::day::Day;
use std::collections::{HashMap, HashSet, VecDeque};

pub struct Day06 {}

fn parse(input: &String) -> HashMap<usize, HashSet<usize>> {
    let mut map: HashMap<usize, HashSet<usize>> = HashMap::new();

    for line in input.lines() {
        let (start, ends) = line.split_once("-").unwrap();
        for end in ends.split(",") {
            let key = str::parse::<usize>(start).unwrap();
            let value = str::parse::<usize>(end).unwrap();
            map.entry(key).or_default().insert(value);
            map.entry(value).or_default().insert(key);
        }
    }
    map
}

impl Day for Day06 {
    fn get_id(&self) -> String {
        "day_06".to_string()
    }

    fn get_index(&self) -> u8 {
        6
    }

    fn part_a(&self, input: &String) -> String {
        let neighbors = parse(input);

        // Find the 4 corners.
        let corners = neighbors
            .iter()
            .filter(|(_, v)| v.len() == 2)
            .map(|(&k, v)| k)
            .collect::<Vec<usize>>();

        // Find the distances from the corners.
        let mut partial_distance_matrix = HashMap::new();
        for corner in corners {
            // Track distances.
            let mut distances = HashMap::new();
            distances.insert(corner, 0);

            // Exploration queue!
            let mut queue = VecDeque::new();
            queue.push_back(corner);

            // Keep track of visited.
            let mut visited = HashSet::new();
            visited.insert(corner);

            // Fill the matrix
            while !queue.is_empty() {
                let current = queue.pop_front().unwrap();
                let new_distance = distances.get(&current).unwrap() + 1;

                for &next in neighbors.get(&current).unwrap_or(&HashSet::new()).iter() {
                    if visited.contains(&next) {
                        continue;
                    }

                    visited.insert(next);
                    distances.insert(next, new_distance);
                    queue.push_back(next);
                }
            }

            partial_distance_matrix.insert(corner, distances);
        }

        // Find the node that is equidistant from all corners by making sets of tuples and taking the overlap.
        let common_distant_nodes = partial_distance_matrix
            .iter()
            .map(|(k, v)| v.iter().collect::<HashSet<_>>())
            .reduce(|mut acc, s| {
                acc.retain(|x| s.contains(x));
                acc
            })
            .unwrap();

        common_distant_nodes.iter().next().unwrap().0.to_string()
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
        Day06 {}.test_day_part(&'a')
    }

    #[test]
    fn test_day_b() -> Result<(), String> {
        Day06 {}.test_day_part(&'b')
    }
}
