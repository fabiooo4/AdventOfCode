use std::fmt::Display;

use crate::{Solution, SolutionPair};

///////////////////////////////////////////////////////////////////////////////

pub fn solve(input: &str) -> SolutionPair {
    let forest: Forest = parse_input(input);

    let sol1: usize = forest.count_squares();
    let sol2: u64 = 0;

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
}
