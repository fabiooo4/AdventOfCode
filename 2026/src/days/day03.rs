use std::fmt::Display;

use crate::{Solution, SolutionPair};

///////////////////////////////////////////////////////////////////////////////

pub fn solve(input: &str) -> SolutionPair {
    let forest: Forest = parse_input(input);
    println!("{forest}");

    let sol1: u64 = 0;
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
        println!("{self}");

        let mut count = 0;
        for (y, row) in self.tiles.iter().enumerate() {
            for (x, tile) in row.iter().enumerate() {
                match tile {
                    Tile::Ground => continue,
                    Tile::Tree => {
                        if self.is_square(x, y) {
                            count += 1;
                        }
                    }
                }
            }
        }

        count
    }

    fn row_tree_pos(&self, x: usize, y: usize) -> Option<(usize, usize)> {
        for (y, row) in self.tiles[y..].iter().enumerate() {
            for (x, tile) in row[x + 1..].iter().enumerate() {
                match tile {
                    Tile::Ground => continue,
                    Tile::Tree => return Some((x + 1, y)),
                }
            }
        }

        None
    }

    // fn col_tree_pos(&self, x: usize, y: usize) -> Option<(usize, usize)> {
    //     for sub_x in y + 1..self.tiles.len() {
    //         for sub_y in x..self
    //             .tiles
    //             .first()
    //             .expect("Failed to index in empty forest")
    //             .len()
    //         {
    //             let idx_err = "Failed to index in forest column";
    //             let tile = self.tiles.get(x).expect(idx_err).get(y).expect(idx_err);
    //
    //             match tile {
    //                 Tile::Ground => continue,
    //                 Tile::Tree => return Some((sub_x, sub_y)),
    //             }
    //         }
    //     }
    //
    //     None
    // }

    fn has_tree_in_col(&self, x: usize, y: usize, side: usize) -> bool {
        let expected_pos = (x, y + side);

        println!("expected_pos: {expected_pos:?}");
        let expected_tile = match self.tiles.get(expected_pos.0) {
            Some(row) => match row.get(expected_pos.1) {
                Some(tile) => tile,
                None => return false,
            },

            None => return false,
        };

        println!("expected_tile: {expected_tile}");

        match expected_tile {
            Tile::Ground => false,
            Tile::Tree => true,
        }
    }

    fn is_square(&self, x: usize, y: usize) -> bool {
        let top_left = (x, y);

        println!("\ntop_left = {top_left:?}");

        let top_right = self.row_tree_pos(top_left.0, top_left.1);
        let top_right = match top_right {
            Some(top_right) => (top_right.0 + top_left.0, top_right.1 + top_left.1),
            None => return false,
        };

        println!("top_right = {top_right:?}");

        let h_distance = top_right.0.saturating_sub(top_left.0);

        self.has_tree_in_col(top_left.0, top_left.1, h_distance)
            && self.has_tree_in_col(top_right.0, top_right.1, h_distance)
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
