use crate::{Solution, SolutionPair};

///////////////////////////////////////////////////////////////////////////////

pub fn solve(input: &str) -> SolutionPair {
    let instructions = parse_input(input);
    let mut waypoints = Waypoints::new("roygbv");

    let sol1: usize = waypoints.run_program(&instructions);

    let mut waypoints = Waypoints::new("roygbv");
    let rearranged_instructions = waypoints.rearrange_program(&instructions);
    let sol2: usize = waypoints.run_program(&rearranged_instructions);

    (Solution::from(sol1), Solution::from(sol2))
}

fn parse_input(input: &str) -> Vec<char> {
    input.trim().chars().collect()
}

#[derive(Debug)]
struct Waypoints {
    str: String,
    distance: usize,
}

impl Waypoints {
    pub fn new(str: &str) -> Self {
        Self {
            str: str.to_owned(),
            distance: 0,
        }
    }

    fn run_program(&mut self, program: &[char]) -> usize {
        for instruction in program {
            self.jump_to(instruction);
        }

        self.distance
    }

    fn jump_to(&mut self, instruction: &char) {
        if !self.str.contains(*instruction) {
            return;
        }

        self.distance += self.instruction_value(instruction);

        #[cfg(feature = "debug")]
        {
            println!(
                "{instruction}: {self:?} -> {}",
                self.str
                    .chars()
                    .nth(self.distance % self.str.len())
                    .expect("Index in waypoints out of bounds")
            );

            println!()
        }
    }

    fn instruction_value(&self, instruction: &char) -> usize {
        let current_pos = (self.distance % self.str.len()) as isize;
        let mut instruction_value: isize = self
            .str
            .char_indices()
            .find(|(_, w)| *w == *instruction)
            .expect("Failed to find instruction inside waypoints")
            .0 as isize
            - current_pos;

        if instruction_value <= 0 {
            instruction_value += self.str.len() as isize;
        }

        #[cfg(feature = "debug")]
        {
            println!("C: {current_pos}");
            println!("VALUE: {instruction_value}");
        }

        instruction_value as usize
    }

    fn rearrange_program(&self, program: &[char]) -> Vec<char> {
        let mut rearranged: Vec<char> = Vec::with_capacity(program.len());
        let mut program = program.to_owned();

        #[cfg(feature = "debug")]
        println!("Program before rearranging: {program:?}");

        for _ in 0..program.len() {
            let max_val_instruction_idx = program
                .iter()
                .enumerate()
                .map(|(idx, instruction)| (idx, self.instruction_value(instruction)))
                .max_by_key(|(_, value)| *value)
                .expect("Failed to get maximum value instruction")
                .0;

            let max_val_instruction = program.remove(max_val_instruction_idx);
            rearranged.push(max_val_instruction);

            #[cfg(feature = "debug")]
            {
                println!("P: {program:?}");
                println!("R: {rearranged:?}");
            }
        }

        rearranged
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part1_example() {
        let input = "obbvb";
        let instructions = parse_input(input);
        let mut waypoints = Waypoints::new("roygbv");

        assert_eq!(16, waypoints.run_program(&instructions))
    }

    #[test]
    fn part2_example1() {
        let input = "rybryb";
        let instructions = parse_input(input);
        let mut waypoints = Waypoints::new("roygbv");

        let rearranged_instructions = waypoints.rearrange_program(&instructions);

        assert_eq!(
            "rrbbyy".chars().collect::<Vec<char>>(),
            rearranged_instructions
        );
        assert_eq!(32, waypoints.run_program(&rearranged_instructions))
    }

    #[test]
    fn part2_example2() {
        let input = "vrvbvg";
        let instructions = parse_input(input);
        let mut waypoints = Waypoints::new("roygbv");

        let rearranged_instructions = waypoints.rearrange_program(&instructions);

        assert_eq!(
            "rvvvbg".chars().collect::<Vec<char>>(),
            rearranged_instructions
        );
        assert_eq!(33, waypoints.run_program(&rearranged_instructions))
    }

    #[test]
    fn part2_example3() {
        let input = "groovyyoyo";
        let instructions = parse_input(input);
        let mut waypoints = Waypoints::new("roygbv");

        let rearranged_instructions = waypoints.rearrange_program(&instructions);

        assert_eq!(55, waypoints.run_program(&rearranged_instructions))
    }

    #[test]
    fn part2_example4() {
        let input = "roygbvroygbvroygbv";
        let instructions = parse_input(input);
        let mut waypoints = Waypoints::new("roygbv");

        let rearranged_instructions = waypoints.rearrange_program(&instructions);
        assert_eq!(103, waypoints.run_program(&rearranged_instructions))
    }
}
