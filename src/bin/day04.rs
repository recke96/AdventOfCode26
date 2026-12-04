use aoc_26::Color;
use std::{error::Error, fs};

type Input = Vec<Vec<Option<Color>>>;

fn parse(input: &str) -> Input {
    input
        .lines()
        .map(|l| l.chars().map(|c| Color::try_from(c).ok()).collect())
        .collect()
}

fn part1(input: &Input) -> u32 {
    todo!()
}

fn find_loop(code: &[Color]) -> &[Color] {
    let mut pattern = &code[0..0];

    for pattern_len in 1..code.len() {
        let mut pattern_valid = true;
        pattern = &code[0..pattern_len];

        'pattern_check: for chunk in code.chunks(pattern_len).skip(1) {
            // Part barcode into chunks of current pattern len
            // Skipping first chunk - it's the pattern itself
            for i in 0..chunk.len() {
                // chunk.len() is <= pattern.len() (only smaller on the last maybe partal chunk)
                // This is also the reason for _not_ using '==', we want a matching prefix to count as well
                if chunk[i] != pattern[i] {
                    pattern_valid = false;
                    break 'pattern_check;
                }
            }
        }

        if pattern_valid {
            break;
        }
    }

    pattern
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("inputs/day04.txt")?;
    let data = parse(&input);
    // println!("part 1: {}", part1(&data));
    // println!("part 2: {}", part2(&data));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_loop_nogaps() {
        let data = [
            Color::Red,
            Color::Green,
            Color::Blue,
            Color::Red,
            Color::Green,
            Color::Blue,
            Color::Red,
            Color::Green,
            Color::Blue,
            Color::Red,
        ];
        assert_eq!(find_loop(&data), &[Color::Red, Color::Green, Color::Blue]);
    }
}
