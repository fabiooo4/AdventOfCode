use std::{fmt::Display, ops::Add};

use crate::{Solution, SolutionPair};

///////////////////////////////////////////////////////////////////////////////

pub fn solve(input: &str) -> SolutionPair {
    let forest: Forest = parse_input(input);

    let sol1: usize = forest.count_squares();
    let sol2: usize = forest.count_squares() + forest.count_rotated_squares();

    (Solution::from(sol1), Solution::from(sol2))
}

fn parse_input(input: &str) -> Forest {
    input
        .trim()
        .lines()
        .map(|line| line.trim().chars().map(Tile::from).collect::<Vec<Tile>>())
        .collect::<Vec<Vec<Tile>>>()
        .into()
}

#[derive(PartialEq)]
enum Tile {
    Ground,
    Tree,
}

impl From<char> for Tile {
    fn from(value: char) -> Self {
        match value {
            '.' => Tile::Ground,
            '#' => Tile::Tree,
            c => panic!("Wrong character '{c}' in input file"),
        }
    }
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Tile::Ground => write!(f, "."),
            Tile::Tree => write!(f, "#"),
        }
    }
}

struct Forest {
    tiles: Vec<Vec<Tile>>,
}

impl Display for Forest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in &self.tiles {
            for col in row {
                write!(f, "{}", col)?;
            }
            writeln!(f)?;
        }

        Ok(())
    }
}

impl From<Vec<Vec<Tile>>> for Forest {
    fn from(value: Vec<Vec<Tile>>) -> Self {
        Self { tiles: value }
    }
}

impl Forest {
    fn count_squares(&self) -> usize {
        let mut count = 0;
        for (y, row) in self.tiles.iter().enumerate() {
            for (x, tile) in row.iter().enumerate() {
                match tile {
                    Tile::Ground => continue,
                    Tile::Tree => {
                        count += self.squares_from(x, y);
                    }
                }
            }
        }

        count
    }

    fn count_rotated_squares(&self) -> usize {
        let mut count = 0;
        for (y, row) in self.tiles.iter().enumerate() {
            for (x, tile) in row.iter().enumerate() {
                match tile {
                    Tile::Ground => continue,
                    Tile::Tree => {
                        count += self.rotated_squares_from(x, y);
                    }
                }
            }
        }

        count
    }

    fn squares_from(&self, x: usize, y: usize) -> usize {
        let top_left = (x, y);

        let mut count = 0;
        for top_right in self.row_tree_pos(top_left) {
            let h_distance = top_right.0.saturating_sub(top_left.0);

            if self.has_tree_in_col(top_left, h_distance)
                && self.has_tree_in_col(top_right, h_distance)
            {
                count += 1;
            }
        }

        count
    }

    fn rotated_squares_from(&self, x: usize, y: usize) -> usize {
        let height = self.tiles.len();
        let width = self.tiles.first().unwrap().len();

        let mut count = 0;
        let top_left = (x, y);
        for col in x..self.tiles.first().unwrap().len() {
            let forward_tile = (col, y);

            for top_right in self.col_tree_pos(forward_tile) {
                let offset = (top_right.0 - top_left.0, top_right.1 - top_left.1);

                if offset.1 > top_left.0 || offset.1 > top_right.0 {
                    continue;
                }

                let bottom_left = (top_left.0 - offset.1, top_left.1 + offset.0);
                let bottom_right = (top_right.0 - offset.1, top_right.1 + offset.0);

                if bottom_left.0 >= width
                    || bottom_right.0 >= width
                    || bottom_left.1 >= height
                    || bottom_right.1 >= height
                {
                    continue;
                }

                let bottom_left_tile = &self.tiles[bottom_left.1][bottom_left.0];
                let bottom_right_tile = &self.tiles[bottom_right.1][bottom_right.0];

                if *bottom_left_tile == Tile::Tree && *bottom_right_tile == Tile::Tree {
                    count += 1;
                }
            }
        }

        count
    }

    /// Position of all the trees in a row after `pos`
    fn row_tree_pos(&self, pos: (usize, usize)) -> Vec<(usize, usize)> {
        let mut trees = vec![];
        let row = self.tiles.get(pos.1).expect("Failed to index in forest");

        for (col, tile) in row[pos.0..].iter().skip(1).enumerate() {
            match tile {
                Tile::Ground => continue,
                Tile::Tree => trees.push((col + 1 + pos.0, pos.1)),
            }
        }

        trees
    }

    /// Position of all the trees in a column under `pos`
    fn col_tree_pos(&self, pos: (usize, usize)) -> Vec<(usize, usize)> {
        let mut trees = vec![];

        if pos.1 + 1 >= self.tiles.len() || (pos.0 + 1) >= self.tiles.first().unwrap().len() {
            return trees;
        }

        for row in (pos.1 + 1)..self.tiles.len() {
            let tile = &self.tiles[row][pos.0 + 1];
            match tile {
                Tile::Ground => continue,
                Tile::Tree => trees.push((pos.0 + 1, row)),
            }
        }

        trees
    }

    fn has_tree_in_col(&self, pos: (usize, usize), length: usize) -> bool {
        let expected_pos = (pos.0, pos.1 + length);
        if expected_pos.1 >= self.tiles.len() || expected_pos.0 >= self.tiles.first().unwrap().len()
        {
            return false;
        }

        let expected_tile = match self.tiles.get(expected_pos.1) {
            Some(row) => match row.get(expected_pos.0) {
                Some(tile) => tile,
                None => return false,
            },

            None => return false,
        };

        match expected_tile {
            Tile::Ground => false,
            Tile::Tree => true,
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn one_square_1() {
        let input = "
        #...#
        .....
        .....
        .....
        #...#
        ";

        let forest = parse_input(input);
        assert_eq!(forest.count_squares(), 1);
        assert_eq!(forest.count_rotated_squares(), 0);
    }

    #[test]
    fn one_square_2() {
        let input = "
        .#..#
        .....
        .....
        .#..#
        .....
        ";

        let forest = parse_input(input);
        assert_eq!(forest.count_squares(), 1);
        assert_eq!(forest.count_rotated_squares(), 0);
    }

    #[test]
    fn one_square_3() {
        let input = "
        .....
        .....
        .##..
        .##..
        .....
        ";

        let forest = parse_input(input);
        assert_eq!(forest.count_squares(), 1);
        assert_eq!(forest.count_rotated_squares(), 0);
    }

    #[test]
    fn one_square_4() {
        let input = "
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#
        ";

        let forest = parse_input(input);
        assert_eq!(forest.count_squares(), 1);
        assert_eq!(forest.count_squares() + forest.count_rotated_squares(), 5);
    }

    #[test]
    fn two_squares_1() {
        let input = "
        #..#
        .##.
        .##.
        #..#
        ";

        let forest = parse_input(input);
        assert_eq!(forest.count_squares(), 2);
    }

    #[test]
    fn two_squares_2() {
        let input = "
        #...#
        .....
        ..#.#
        .....
        #.#.#
        ";

        let forest = parse_input(input);
        assert_eq!(forest.count_squares(), 2);
    }

    #[test]
    fn two_squares_3() {
        let input = "
        #...#..
        .......
        ..#...#
        .......
        #...#..
        .......
        ..#...#
        ";

        let forest = parse_input(input);
        assert_eq!(forest.count_squares(), 2);
    }

    #[test]
    fn two_squares_4() {
        let input = "
        .##..
        .##.#
        .....
        #.##.
        ..##.
        ";

        let forest = parse_input(input);
        assert_eq!(forest.count_squares(), 2);
    }

    #[test]
    fn five_squares() {
        let input = "
        #.#.#
        .....
        #.#.#
        .....
        #.#.#
        ";

        let forest = parse_input(input);
        assert_eq!(forest.count_squares(), 5);
    }

    #[test]
    fn thirty_squares() {
        let input = "
        #####
        #####
        #####
        #####
        #####
        ";

        let forest = parse_input(input);
        assert_eq!(forest.count_squares(), 30);
    }

    #[test]
    fn part2_example1() {
        let input = "
        .#...
        ....#
        .....
        #....
        ...#.
        ";

        let forest = parse_input(input);
        assert_eq!(forest.count_rotated_squares(), 1);
    }

    #[test]
    fn part2_example2() {
        let input = "
        ..#..
        .....
        #...#
        .....
        ..#..
        ";

        let forest = parse_input(input);
        assert_eq!(forest.count_rotated_squares(), 1);
    }

    #[test]
    fn part2_example3() {
        let input = "
        ....#..
        .......
        #......
        .......
        ......#
        .......
        ..#....
        ";

        let forest = parse_input(input);
        assert_eq!(forest.count_rotated_squares(), 1);
    }

    #[test]
    fn part2_example4() {
        let input = "
        #..#..#
        .......
        .......
        #..#..#
        .......
        .......
        #..#..#
        ";

        let forest = parse_input(input);
        assert_eq!(forest.count_squares() + forest.count_rotated_squares(), 6);
    }

    #[test]
    fn part2_example5() {
        let input = "
        ..#....
        ....#..
        .#....#
        ...#...
        #....#.
        ..#....
        ....#..
        ";

        let forest = parse_input(input);
        assert_eq!(forest.count_squares() + forest.count_rotated_squares(), 6);
    }

    #[test]
    fn part2_example6() {
        let input = "
        #######
        #######
        #######
        #######
        #######
        #######
        #######
        ";

        let forest = parse_input(input);
        assert_eq!(forest.count_squares() + forest.count_rotated_squares(), 196);
    }
}
