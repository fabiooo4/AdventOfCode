use crate::{Solution, SolutionPair};
use std::collections::HashMap;

///////////////////////////////////////////////////////////////////////////////

pub fn solve(input: &str) -> SolutionPair {
    let input = parse_input(input);
    let mut hash_map: HashMap<usize, usize> = HashMap::new();

    input.iter().for_each(|value| {
        hash_map
            .entry(*value)
            .and_modify(|counter| *counter += 1)
            .or_insert(0);
    });

    // Your solution here...
    let sol1: usize = multiply_top_three(&hash_map);
    let sol2: usize = multiply_bottom_three(&hash_map);

    (Solution::from(sol1), Solution::from(sol2))
}

fn multiply_top_three(hash_map: &HashMap<usize, usize>) -> usize {
    let mut list: Vec<(&usize, &usize)> = hash_map.iter().collect();
    list.sort_by_key(|(_, a)| *a);
    list.iter().rev().map(|e| e.0).take(3).product()
}

fn multiply_bottom_three(hash_map: &HashMap<usize, usize>) -> usize {
    let mut list: Vec<(&usize, &usize)> = hash_map.iter().collect();
    list.sort_by_key(|(_, a)| *a);
    list.iter().map(|e| e.0).take(3).product()
}

fn parse_input(input: &str) -> Vec<usize> {
    input
        .trim()
        .lines()
        .map(|line| line.trim().parse().expect("Failed to parse input"))
        .collect()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn example_input() {
        let input = "
            57
            57
            55
            57
            76
            78
            57
            45
            43
            78
            43
            76
            43
            78
            57
            45
            57
            76
            43
            43
            76
        ";
        let parsed = parse_input(input);
    }
}
