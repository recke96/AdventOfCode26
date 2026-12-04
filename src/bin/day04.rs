use aoc_26::Color;
use std::{error::Error, fs};

type Input = Vec<Vec<Option<Color>>>;

fn parse(input: &str) -> Input {
    input
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| l.trim().chars().map(|c| Color::try_from(c).ok()).collect())
        .collect()
}

fn part1(input: &Input) -> usize {
    let mut instruction_count = 0;

    for code in input {
        instruction_count += min_loop_len(code);
    }

    instruction_count
}

fn part2(input: &Input) -> usize {
    let full_input = input.iter().flatten().copied().collect::<Vec<_>>();
    min_loop_len(&full_input)
}

fn min_loop_len(code: &[Option<Color>]) -> usize {
    let mut pattern = Vec::new();

    for pattern_len in 1..=code.len() {
        let mut pattern_valid = true;
        pattern = code[0..pattern_len].iter().collect();

        'pattern_check: for chunk in code.chunks(pattern_len).skip(1) {
            // Part barcode into chunks of current pattern len
            // Skipping first chunk - it's the pattern itself
            for i in 0..chunk.len() {
                // chunk.len() is <= pattern.len() (only smaller on the last maybe partal chunk)
                // This is also the reason for _not_ using '==', we want a matching prefix to count as well
                match (chunk[i], *pattern[i]) {
                    (None, None | Some(_)) => (), // chunk is wildcard so it matches any pattern color (incl. wildcard)
                    (Some(_), None) => {
                        // Chunk has a color, pattern is wildcard - pattern needs to commit
                        pattern[i] = &chunk[i];
                    }
                    (Some(cc), Some(pc)) if cc == pc => (), // chunk matches pattern, continue
                    (Some(_), Some(_)) => {
                        pattern_valid = false;
                        break 'pattern_check;
                    }
                }
            }
        }

        if pattern_valid {
            break;
        }
    }

    pattern.len()
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("inputs/day04.txt")?;
    let data = parse(&input);
    println!("part 1: {}", part1(&data));
    println!("part 2: {}", part2(&data));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_loop_nogaps() {
        let data = [
            Some(Color::Red),
            Some(Color::Green),
            Some(Color::Blue),
            Some(Color::Red),
            Some(Color::Green),
            Some(Color::Blue),
            Some(Color::Red),
            Some(Color::Green),
            Some(Color::Blue),
            Some(Color::Red),
        ];
        assert_eq!(min_loop_len(&data), 3);
    }

    #[test]
    fn find_loop_gaps() {
        let data = [None, Some(Color::Red), Some(Color::Violet)];
        assert_eq!(min_loop_len(&data), 2);
    }

    #[test]
    fn find_loop_onlygaps() {
        let data = [None, None, None];
        assert_eq!(min_loop_len(&data), 1);
    }

    #[test]
    fn find_loop_noloop() {
        let data = [Some(Color::Blue), Some(Color::Red), Some(Color::Violet)];
        assert_eq!(min_loop_len(&data), 3);
    }

    #[test]
    fn find_loop_single() {
        let data = [Some(Color::Red)];
        assert_eq!(min_loop_len(&data), 1);
    }

    #[test]
    fn part1_example() {
        let example = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???";
        let data = parse(example);
        assert_eq!(part1(&data), 16);
    }

    #[test]
    fn part2_example() {
        let example = "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r\n";
        let data = parse(example);
        assert_eq!(part2(&data), 16);
    }
}
