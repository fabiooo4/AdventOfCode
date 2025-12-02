use crate::{Solution, SolutionPair};

///////////////////////////////////////////////////////////////////////////////

pub fn solve(input: &str) -> SolutionPair {
    let instructions: Vec<Instruction> = parse_input(input);

    let sol1: u32 = exec_zero_cnt(&instructions, 50);
    let sol2: u32 = exec_wrap_cnt(&instructions, 50);

    (Solution::from(sol1), Solution::from(sol2))
}

/// Executes the list of instructions on a dial and counts the number of times it lands on zero
fn exec_zero_cnt(instructions: &Vec<Instruction>, starting_dial: u32) -> u32 {
    let mut dial: u32 = starting_dial;
    let mut zero_cnt = 0;

    for instruction in instructions {
        dial = match instruction.direction {
            Direction::Right => (dial + instruction.number).rem_euclid(100),
            Direction::Left => ((dial as i32 - instruction.number as i32).rem_euclid(100)) as u32,
        };

        if dial == 0 {
            zero_cnt += 1;
        }
    }

    zero_cnt
}

/// Executes the list of instructions on a dial and counts the number of times it wraps around zero
fn exec_wrap_cnt(instructions: &Vec<Instruction>, starting_dial: u32) -> u32 {
    let mut unwrapped_dial: i32 = starting_dial as i32;
    let mut wrap_cnt: u32 = 0;

    for instruction in instructions {
        let starting_from_zero = unwrapped_dial == 0;

        #[cfg(feature = "debug")]
        print!("{instruction:02?}\t");

        #[cfg(feature = "debug")]
        print!("Dial: {unwrapped_dial:02}\t");

        // Dial in range 0..100
        unwrapped_dial = match instruction.direction {
            Direction::Right => unwrapped_dial + instruction.number as i32,
            Direction::Left => unwrapped_dial - instruction.number as i32,
        };

        #[cfg(feature = "debug")]
        print!("Unwrapped: {unwrapped_dial:02}\t");

        // Wrap dial
        let wrapped_dial = unwrapped_dial.rem_euclid(100);

        #[cfg(feature = "debug")]
        print!("Wrapped: {wrapped_dial:02}\t");

        // Check overflows/underflows
        if !(0..=100).contains(&unwrapped_dial) {
            if unwrapped_dial.abs() < 100 {
                wrap_cnt += 1;

                #[cfg(feature = "debug")]
                print!("Added: 1\t");
            } else {
                wrap_cnt += unwrapped_dial.unsigned_abs() / 100;

                #[cfg(feature = "debug")]
                print!("Added: {}\t", unwrapped_dial.unsigned_abs() / 100);
            }
        }

        // Check if landed on 0
        if wrapped_dial == 0 {
            #[cfg(feature = "debug")]
            print!("Added: 1\t");
            wrap_cnt += 1;
        }

        #[cfg(feature = "debug")]
        println!();

        // Don't count a wrap if the dial starts at 0
        if starting_from_zero && instruction.direction == Direction::Left {
            wrap_cnt -= 1;
        }

        unwrapped_dial = wrapped_dial;
    }

    wrap_cnt
}

#[derive(Debug, PartialEq)]
struct Instruction {
    direction: Direction,
    number: u32,
}
impl Instruction {
    fn new(direction: Direction, number: u32) -> Self {
        Self { direction, number }
    }
}

// impl Add<Instruction> for u32 {
//
//
// }

#[derive(Debug, PartialEq)]
enum Direction {
    Right,
    Left,
}
impl TryFrom<char> for Direction {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'L' => Ok(Direction::Left),
            'R' => Ok(Direction::Right),
            _ => Err(String::from("Failed to convert character to direction")),
        }
    }
}

fn parse_input(input: &str) -> Vec<Instruction> {
    input
        .trim()
        .lines()
        .map(|line| {
            Instruction::new(
                Direction::try_from(
                    line.trim()
                        .chars()
                        .next()
                        .expect("No direction character found"),
                )
                .unwrap_or_else(|err| panic!("{err}")),
                line.trim()[1..]
                    .parse()
                    .expect("Failed to parse instruction number"),
            )
        })
        .collect()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_parse() {
        let input = "L1\nR2\nL3\nR4";
        let parsed = parse_input(input);

        assert_eq!(
            parsed,
            vec![
                Instruction::new(Direction::Left, 1),
                Instruction::new(Direction::Right, 2),
                Instruction::new(Direction::Left, 3),
                Instruction::new(Direction::Right, 4)
            ]
        )
    }

    #[test]
    #[should_panic]
    fn test_parse_panic_number() {
        let input = "L\nR2\nL3\nR4";
        let _ = parse_input(input);
    }

    #[test]
    #[should_panic]
    fn test_parse_panic_direction() {
        let input = "1\nR2\nL3\nR4";
        let _ = parse_input(input);
    }

    #[test]
    fn test_count_zeros() {
        let input = "L68
                     L30
                     R48
                     L5
                     R60
                     L55
                     L1
                     L99
                     R14
                     L82";

        let instructions = parse_input(input);
        let zero_cnt = exec_zero_cnt(&instructions, 50);

        assert_eq!(zero_cnt, 3);
    }

    #[test]
    fn test_wrap_simple_r() {
        let input = "R50";

        let instructions = parse_input(input);
        let wrap_cnt = exec_wrap_cnt(&instructions, 50);

        assert_eq!(wrap_cnt, 1);
    }

    #[test]
    fn test_wrap_simple_l() {
        let input = "L50";

        let instructions = parse_input(input);
        let wrap_cnt = exec_wrap_cnt(&instructions, 50);

        assert_eq!(wrap_cnt, 1);
    }

    #[test]
    fn test_wrap_simple_l_zero() {
        let input = "L2";

        let instructions = parse_input(input);
        let wrap_cnt = exec_wrap_cnt(&instructions, 0);

        assert_eq!(wrap_cnt, 0);
    }

    #[test]
    fn test_wrap_simple_r_zero() {
        let input = "L2";

        let instructions = parse_input(input);
        let wrap_cnt = exec_wrap_cnt(&instructions, 0);

        assert_eq!(wrap_cnt, 0);
    }

    #[test]
    fn test_wrap_simple_lr() {
        let input = "L1
                     R1";

        let instructions = parse_input(input);
        let wrap_cnt = exec_wrap_cnt(&instructions, 0);

        assert_eq!(wrap_cnt, 1);
    }

    #[test]
    fn test_wrap_101() {
        let input = "R101
                     R101
                     R101";

        let instructions = parse_input(input);
        let wrap_cnt = exec_wrap_cnt(&instructions, 0);

        assert_eq!(wrap_cnt, 3);
    }

    #[test]
    fn test_count_wraps() {
        let input = "L68
                     L30
                     R48
                     L5
                     R60
                     L55
                     L1
                     L99
                     R14
                     L82";

        let instructions = parse_input(input);
        let wrap_cnt = exec_wrap_cnt(&instructions, 50);

        assert_eq!(wrap_cnt, 6);
    }
}
