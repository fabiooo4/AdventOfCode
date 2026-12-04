use crate::{Solution, SolutionPair};

///////////////////////////////////////////////////////////////////////////////

pub fn solve(input: &str) -> SolutionPair {
    let barcodes = parse_input(input);

    let sol1: usize = Barcode::count_min_instruction_len(barcodes);

    let mega_barcode = parse_input_part2(input);
    let sol2: usize = mega_barcode.min_instruction_len().0;

    (Solution::from(sol1), Solution::from(sol2))
}

fn parse_input(input: &str) -> Vec<Barcode> {
    input
        .trim()
        .lines()
        .map(|l| Barcode(l.trim().to_owned()))
        .collect()
}

fn parse_input_part2(input: &str) -> Barcode {
    Barcode(input.trim().lines().map(|l| l.trim()).collect())
}

#[derive(Debug)]
struct Barcode(String);

impl Barcode {
    fn count_min_instruction_len(barcodes: Vec<Barcode>) -> usize {
        barcodes
            .iter()
            .map(|barcode| Barcode::min_instruction_len(barcode).0)
            .sum()
    }

    fn min_instruction_len(&self) -> (usize, String) {
        let barcode: Vec<char> = self.0.chars().collect();
        let mut instruction: Vec<char> = vec![];

        let mut found = false;
        while !found {
            let mut barcode = barcode.clone();
            instruction = vec!['?'; instruction.len() + 1];

            let len = instruction.len();
            if len >= self.0.len() {
                return (len, instruction.iter().collect());
            }

            // Add padding to make sure the instruction length fits in the barcode length
            let rem = barcode.len() % len;
            if rem > 0 {
                barcode.append(&mut vec!['?'; len]);
            }

            // Compare instruction with all substrings of barcode of length len
            'outer: for substring in barcode.windows(len).step_by(len) {
                for (i_char, b_char) in instruction.iter_mut().zip(substring) {
                    // Collapse the state of the instruction char
                    if *i_char == '?' && *b_char != '?' {
                        *i_char = *b_char;
                    }

                    found = *b_char == '?' || *i_char == *b_char;

                    if !found {
                        break 'outer;
                    }
                }
            }
        }

        (instruction.len(), instruction.iter().collect())
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part1_example1() {
        let barcode = Barcode(String::from("rgbrgbrgbr"));

        assert_eq!(barcode.min_instruction_len(), (3, String::from("rgb")));
    }

    #[test]
    fn part1_example2() {
        let barcode = Barcode(String::from("?rv"));

        assert_eq!(barcode.min_instruction_len(), (2, String::from("vr")));
    }

    #[test]
    fn part1_example3() {
        let barcode = Barcode(String::from("o??v???y"));

        assert_eq!(barcode.min_instruction_len(), (5, String::from("o?yv?")));
    }

    #[test]
    fn part1_example4() {
        let barcode = Barcode(String::from("??bg?v??"));

        assert_eq!(barcode.min_instruction_len(), (4, String::from("?vbg")));
    }

    #[test]
    fn part1_example5() {
        let barcode = Barcode(String::from("??b?????"));

        assert_eq!(barcode.min_instruction_len(), (1, String::from("b")));
    }

    #[test]
    fn part1_example6() {
        let barcode = Barcode(String::from("???"));

        assert_eq!(barcode.min_instruction_len(), (1, String::from("?")));
    }

    #[test]
    fn part1_example7() {
        let barcode = Barcode(String::from("?bvgv?g"));

        assert_eq!(barcode.min_instruction_len(), (6, String::from("?bvgv?")));
    }

    #[test]
    fn part1_example8() {
        let barcode = Barcode(String::from("r??vgy?"));

        assert_eq!(barcode.min_instruction_len(), (7, String::from("rv?vgy")));
    }
}
