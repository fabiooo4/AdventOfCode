use std::{
    collections::{HashMap, HashSet, VecDeque},
    fmt::Display,
    ops::{Add, Mul, Sub},
};

use crate::{Solution, SolutionPair};

///////////////////////////////////////////////////////////////////////////////
///
/// This algo is undeterministic due to HashSet which causes different rotations
/// on creation. On some runs it works correctly, while on others it doesn't.
/// Maybe this can be fixed by trying different rotations of the
/// grid before trying to find a suitable base, but the base should already handle
/// rotations, idk man i'm so tired of this day. :(
pub fn solve(input: &str) -> SolutionPair {
    let lights = parse_input(input);

    let sol1: usize = get_center_light(&lights)
        .expect("Failed to get center light")
        .0;

    let light_grid = LightGrid::new(&lights);

    let target = &light_grid.position(2026);

    let mut sol2: Vec2 = Vec2::new(0, 0);
    match target {
        Some(target_pos) => {
            match light_grid.transform_to_base(
                target_pos,
                [
                    (1, Vec2::new(47, 30)),
                    (2, Vec2::new(29, 59)),
                    (3, Vec2::new(56, 35)),
                ],
            ) {
                Some(transformed_pos) => sol2 = transformed_pos,
                None => eprintln!("Failed to find a suitable base"),
            }
        }
        None => {
            eprintln!("Failed to find light `2026` in grid");
        }
    }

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

/// Returns: (center_light, layers_removed)
fn get_center_light(lights: &HashMap<usize, HashSet<usize>>) -> Option<(usize, usize)> {
    let mut smaller_lights = remove_outer_layer(lights);
    let mut layers_removed = 1;
    loop {
        assert!(!smaller_lights.is_empty());

        if smaller_lights.len() == 1 {
            return Some((*smaller_lights.keys().next()?, layers_removed));
        }

        smaller_lights = remove_outer_layer(&smaller_lights);
        layers_removed += 1;
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Vec2 {
    x: isize,
    y: isize,
}

impl Vec2 {
    fn new(x: isize, y: isize) -> Self {
        Self { x, y }
    }
}

impl From<Vec2> for Solution {
    fn from(value: Vec2) -> Self {
        Self::Str(format!("{},{}", value.x, value.y))
    }
}

impl Add for Vec2 {
    type Output = Vec2;

    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Mul for Vec2 {
    type Output = Vec2;

    fn mul(self, rhs: Self) -> Self::Output {
        Self::new(self.x * rhs.x, self.y * rhs.y)
    }
}

impl Sub for Vec2 {
    type Output = Vec2;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

struct LightGrid {
    lights: Vec<Vec<usize>>,
}

impl LightGrid {
    fn new(lights: &HashMap<usize, HashSet<usize>>) -> Self {
        let (center_light, layers_removed) =
            get_center_light(lights).expect("Failed to get center light");

        let grid_size = (layers_removed * 2) + 1;
        let mut grid: Vec<Vec<Option<usize>>> = vec![vec![None; grid_size]; grid_size];

        // Offset to transform -grid_size..grid_size to 0..grid_size
        // (0,0) -> center of the grid
        let transform = |i: isize| (i + layers_removed as isize) as usize;

        let mut explored: HashSet<usize> = HashSet::new();
        let mut frontier: VecDeque<(usize, Vec2)> = VecDeque::new();

        let mut node_pos = Vec2::new(0, 0);

        // Expand the center and assume a coordinate system
        collapse_center(
            lights,
            &mut grid,
            &transform,
            &mut explored,
            &mut frontier,
            &mut node_pos,
            center_light,
        );

        collapse_diagonals(
            lights,
            &mut grid,
            &transform,
            &mut explored,
            &mut frontier,
            node_pos,
        );

        while let Some((current_node, node_pos)) = frontier.pop_front() {
            explored.insert(current_node);
            let expanded = lights.get(&current_node).unwrap();
            let neighbors = LightGrid::neighbors(&grid, node_pos, transform);

            for e in expanded {
                if !neighbors
                    .iter()
                    .filter_map(|n| n.0)
                    .collect::<Vec<usize>>()
                    .contains(e)
                {
                    let empty_pos = match neighbors.iter().find(|n| n.0.is_none()) {
                        Some(pos) => pos.1,
                        None => continue,
                    };

                    let cell = &mut grid[transform(empty_pos.y)][transform(empty_pos.x)];
                    match cell {
                        None => *cell = Some(*e),
                        _ => continue,
                    }
                }
            }

            collapse_diagonals(
                lights,
                &mut grid,
                &transform,
                &mut explored,
                &mut frontier,
                node_pos,
            );
        }

        LightGrid {
            lights: grid
                .iter()
                .map(|l| l.iter().filter_map(|l| *l).collect())
                .collect(),
        }
    }

    /// Gets the light neighbors of position in a plus shape
    fn neighbors<T: Fn(isize) -> usize>(
        grid: &[Vec<Option<usize>>],
        position: Vec2,
        transform: T,
    ) -> Vec<(Option<usize>, Vec2)> {
        let deltas = [
            Vec2::new(1, 0),
            Vec2::new(0, 1),
            Vec2::new(-1, 0),
            Vec2::new(0, -1),
        ];

        let mut neighbors = Vec::with_capacity(deltas.len());
        for delta in deltas {
            let neighbor_pos = position + delta;
            let y = transform(neighbor_pos.y);
            let x = transform(neighbor_pos.x);

            if x >= grid.len() || y >= grid.len() {
                continue;
            }

            let neighbor = grid[y][x];
            neighbors.push((neighbor, neighbor_pos))
        }

        neighbors
    }

    fn get_target_base_transform(&self, light_coords: [(usize, Vec2); 3]) -> Option<Vec2> {
        // Offset to transform 0..grid_size to -grid_size..grid_size
        let transform_to_normal = |i: usize| i as isize - (self.lights.len() / 2) as isize;

        let mut positions = Vec::with_capacity(light_coords.len());
        for (id, target) in light_coords {
            for (y, row) in self.lights.iter().enumerate() {
                for (x, col) in row.iter().enumerate() {
                    if *col == id {
                        positions.push((
                            id,
                            Vec2::new(transform_to_normal(x), transform_to_normal(y)),
                            target,
                        ));
                    }
                }
            }
        }
        let bases = LightGrid::bases();

        let mut correct_offset = None;
        'outer: for (_, pos, target) in &positions {
            for base in bases {
                let i = base.first().unwrap();
                let j = base.last().unwrap();

                let offset = *target - (*pos * *i) + (*pos * *j);
                let transform_to_base = |normal_pos: &Vec2| *normal_pos + offset;

                let is_base_correct = !positions.iter().any(|(_, normal_pos, target)| {
                    let transformed = transform_to_base(normal_pos);
                    transformed != *target
                });

                if is_base_correct {
                    correct_offset = Some(offset);
                    break 'outer;
                }
            }
        }

        correct_offset
    }

    fn transform_to_base(
        &self,
        normal_pos: &Vec2,
        light_coords: [(usize, Vec2); 3],
    ) -> Option<Vec2> {
        let offset = self.get_target_base_transform(light_coords);

        Some(*normal_pos + offset?)
    }

    fn position(&self, light: usize) -> Option<Vec2> {
        let transform_to_normal = |i: usize| i as isize - (self.lights.len() / 2) as isize;

        for (y, row) in self.lights.iter().enumerate() {
            for (x, col) in row.iter().enumerate() {
                if *col == light {
                    return Some(Vec2::new(transform_to_normal(x), transform_to_normal(y)));
                }
            }
        }

        None
    }

    fn bases() -> [[Vec2; 2]; 8] {
        [
            [Vec2::new(1, 0), Vec2::new(0, 1)],
            [Vec2::new(-1, 0), Vec2::new(0, 1)],
            [Vec2::new(-1, 0), Vec2::new(0, -1)],
            [Vec2::new(1, 0), Vec2::new(0, -1)],
            [Vec2::new(0, 1), Vec2::new(1, 0)],
            [Vec2::new(0, -1), Vec2::new(1, 0)],
            [Vec2::new(0, -1), Vec2::new(-1, 0)],
            [Vec2::new(0, 1), Vec2::new(-1, 0)],
        ]
    }
}

fn collapse_center(
    lights: &HashMap<usize, HashSet<usize>>,
    grid: &mut [Vec<Option<usize>>],
    transform: &impl Fn(isize) -> usize,
    explored: &mut HashSet<usize>,
    frontier: &mut VecDeque<(usize, Vec2)>,
    node_pos: &mut Vec2,
    current_node: usize,
) {
    let deltas_plus = [
        Vec2::new(1, 0),
        Vec2::new(0, 1),
        Vec2::new(-1, 0),
        Vec2::new(0, -1),
    ];

    grid[transform(node_pos.y)][transform(node_pos.x)] = Some(current_node);
    explored.insert(current_node);

    if let Some(neighbors) = lights.get(&current_node) {
        let mut neighbors: Vec<&usize> = neighbors.iter().collect();
        let len = neighbors.len();
        let mut needs_check = true;
        while needs_check {
            needs_check = false;
            for (idx, pair) in neighbors.windows(2).enumerate() {
                let mut is_adjacent = false;
                let expanded_a = lights.get(pair.first().unwrap()).unwrap();
                let expanded_b = lights.get(pair.last().unwrap()).unwrap();

                for e in expanded_a {
                    if expanded_b.contains(e) && e != &current_node {
                        is_adjacent = true;
                    }
                }

                // Avoid putting opposite two nodes that need to be at distance 2 from eachother
                if !is_adjacent {
                    neighbors.swap((idx + 1) % len, (idx + 2) % len);
                    needs_check = true;
                    break;
                }
            }
        }

        for (&neighbor, delta) in neighbors.iter().zip(deltas_plus) {
            let item = (*neighbor, *node_pos + delta);
            if !frontier.contains(&item) {
                frontier.push_back(item);
            }
            let cell = &mut grid[transform(node_pos.y + delta.y)][transform(node_pos.x + delta.x)];
            match cell {
                None => *cell = Some(*neighbor),
                _ => continue,
            }
        }
    }
}

fn collapse_diagonals(
    lights: &HashMap<usize, HashSet<usize>>,
    grid: &mut Vec<Vec<Option<usize>>>,
    transform: &impl Fn(isize) -> usize,
    explored: &mut HashSet<usize>,
    frontier: &mut VecDeque<(usize, Vec2)>,
    node_pos: Vec2,
) {
    let deltas_cross = [
        Vec2::new(1, 1),
        Vec2::new(-1, -1),
        Vec2::new(1, -1),
        Vec2::new(-1, 1),
    ];

    for delta in deltas_cross {
        if transform((node_pos + delta).x) >= grid.len()
            || transform((node_pos + delta).y) >= grid.len()
        {
            continue;
        }

        let mut connections: Option<&HashSet<usize>> = None;
        for (neighbor, _) in LightGrid::neighbors(&*grid, node_pos + delta, transform) {
            if neighbor.is_none() {
                continue;
            }
            let neighbor = neighbor.unwrap();

            if connections.is_none() {
                connections = lights.get(&neighbor);
                continue;
            }

            for light in lights.get(&neighbor).unwrap_or(&HashSet::new()) {
                if explored.contains(light) {
                    continue;
                }

                if connections.unwrap().contains(light) {
                    let item = (*light, node_pos + delta);
                    if !frontier.contains(&item) {
                        frontier.push_back(item);
                    }

                    let cell =
                        &mut grid[transform(node_pos.y + delta.y)][transform(node_pos.x + delta.x)];
                    match cell {
                        None => *cell = Some(*light),
                        _ => continue,
                    }
                    break;
                }
            }
        }
    }
}

impl Display for LightGrid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in &self.lights {
            for col in row {
                write!(f, "{:6}", col)?;
            }

            writeln!(f)?;
        }

        Ok(())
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
        assert_eq!(get_center_light(&lights).unwrap().0, 6);

        let grid = LightGrid::new(&lights);
        let target = grid.position(7).unwrap();
        assert_eq!(
            grid.transform_to_base(
                &target,
                [
                    (1, Vec2::new(11, 20)),
                    (2, Vec2::new(10, 22)),
                    (3, Vec2::new(12, 20)),
                ]
            ),
            Some(Vec2::new(12, 22))
        )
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
        assert_eq!(get_center_light(&lights).unwrap().0, 6);
    }
}
