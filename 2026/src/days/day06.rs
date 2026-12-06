use std::collections::{HashMap, HashSet};

use crate::{Solution, SolutionPair};

///////////////////////////////////////////////////////////////////////////////

pub fn solve(input: &str) -> SolutionPair {
    let lights = parse_input(input);

    let sol1: usize = get_center_light(&lights).expect("Failed to get center light");
    let sol2: u64 = 0;

    (Solution::from(sol1), Solution::from(sol2))
}

fn parse_input(input: &str) -> HashMap<usize, HashSet<usize>> {
    let mut map = HashMap::with_capacity(input.lines().count());
    input.trim().lines().for_each(|line| {
        if let Some((id, connections)) = line.trim().split_once('-') {
            let connections: HashSet<usize> = connections
                .split(',')
                .map(|c| c.parse().expect("Failed to parse connection"))
                .collect();

            let id: usize = id.parse().expect("Failed to parse id");

            let id_conns = map.entry(id).or_insert(connections.clone());

            for connection in &connections {
                if !id_conns.contains(connection) {
                    id_conns.insert(*connection);
                }
            }

            for connection in connections {
                let connection_conns = map.entry(connection).or_insert(HashSet::from([id]));

                if !connection_conns.contains(&id) {
                    connection_conns.insert(id);
                }
            }
        }
    });

    map
}

fn remove_outer_layer(lights: &HashMap<usize, HashSet<usize>>) -> HashMap<usize, HashSet<usize>> {
    let mut new_lights: HashMap<usize, HashSet<usize>> = HashMap::with_capacity(lights.len());

    for (id, conns) in lights {
        if conns.len() == 4 {
            new_lights.insert(*id, conns.clone());
        }
    }

    for (id, conns) in lights.iter().filter(|(_, conn)| conn.len() == 4) {
        let mut new_conns = conns.clone();
        for conn in conns {
            if !new_lights.contains_key(conn) {
                new_conns.remove(conn);
            }
        }
        new_lights.insert(*id, new_conns);
    }

    new_lights
}

fn get_center_light(lights: &HashMap<usize, HashSet<usize>>) -> Option<usize> {
    let mut smaller_lights = remove_outer_layer(lights);
    loop {
        assert!(!smaller_lights.is_empty());

        if smaller_lights.len() == 1 {
            return smaller_lights.keys().next().copied();
        }

        smaller_lights = remove_outer_layer(&smaller_lights);
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part1_example1() {
        let input = "
        7-8
        6-9,8
        1-4,6
        5-7,6,2
        9-2,4
        3-1
        8-3
        ";

        let lights = parse_input(input);

        assert_eq!(
            remove_outer_layer(&lights),
            HashMap::from([(6, HashSet::new())])
        );
        assert_eq!(get_center_light(&lights), Some(6));
    }

    #[test]
    fn part1_example1_big() {
        let input_small = "
        7-8
        6-9,8
        1-4,6
        5-7,6,2
        9-2,4
        3-1
        8-3
        ";

        let input = "
        7-8
        6-9,8
        1-4,6
        5-7,6,2
        9-2,4
        3-1
        8-3
        10-11,25
        11-7,12
        12-8,13
        13-3,14
        14-15
        15-3,16
        16-1,17
        17-4,18
        18-19
        19-4,20
        20-9,21
        21-2,22
        22-23
        23-2,24
        24-5,25
        25-7
        ";

        let lights = parse_input(input);
        let lights_small = parse_input(input_small);

        assert_eq!(remove_outer_layer(&lights), lights_small);
        assert_eq!(get_center_light(&lights), Some(6));
    }
}
