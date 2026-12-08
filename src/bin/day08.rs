use std::{error::Error, fs};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PasswordParams<'a> {
    seed: &'a str,
    start: usize,
    len: usize,
}

fn parse(input: &str) -> Result<PasswordParams<'_>, Box<dyn Error>> {
    let mut lines = input.lines();

    let seed_line = lines.next().ok_or("expected 3 lines, got 0")?;
    let seed = seed_line
        .strip_prefix("Seed: ")
        .ok_or("expected 1st line to be seed")?;

    let start_line = lines.next().ok_or("expected 3 lines, got 1")?;
    let start = start_line
        .strip_prefix("Password start: ")
        .ok_or("expected 2nd line to be start")?
        .parse::<usize>()?;

    let len_line = lines.next().ok_or("expected 3 lines, got 2")?;
    let len = len_line
        .strip_prefix("Password length: ")
        .ok_or("expected 2nd line to be length")?
        .parse::<usize>()?;

    Ok(PasswordParams { seed, start, len })
}

fn part1(input: &PasswordParams<'_>) -> String {
    let mut expansion = input.seed.as_bytes().to_vec(); // assumes ascii
    let mut n = 0usize;

    while expansion.len() < input.start + input.len {
        let offset = n;
        n += 1;
        let prev_len = expansion.len();

        expansion.extend_from_within(offset..offset + n);
        expansion[prev_len..].reverse();
    }

    unsafe { str::from_utf8_unchecked(&expansion[input.start - 1..input.start + input.len - 1]) }
        .to_owned()
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("inputs/day08.txt")?;
    let data = parse(&input)?;
    println!("part 1: {}", part1(&data));
    // println!("part 2: {}", part2(&data));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
Seed: abcde
Password start: 60
Password length: 8
";

    #[test]
    fn test_parse() {
        let params = parse(EXAMPLE).unwrap();
        assert_eq!(
            params,
            PasswordParams {
                seed: "abcde",
                start: 60,
                len: 8
            }
        );
    }

    #[test]
    fn test_part1_example() {
        let params = parse(EXAMPLE).unwrap();
        let pwd = part1(&params);
        assert_eq!(pwd, "dceacbed");
    }
}
