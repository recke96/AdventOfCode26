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
    expand_pwd(input.seed, input.start, input.len)
}

fn part2(input: &PasswordParams<'_>) -> String {
    expand_pwd(input.seed, input.start + 100_000_000_000_000, input.len)
}

fn expand_pwd(seed: &str, start: usize, len: usize) -> String {
    let seed_bytes = seed.as_bytes();
    (start..start + len)
        .map(|i| seed_bytes[trace_idx(seed_bytes.len(), i) - 1] as char)
        .collect()
}

fn trace_idx(seed_len: usize, idx: usize) -> usize {
    let mut trace = idx;

    while trace > seed_len {
        let n = find_n(seed_len, trace);
        trace = len_n(seed_len, n) + n - trace;
    }

    trace
}

fn find_n(seed_len: usize, idx: usize) -> usize {
    let mut n = 0isize;
    let mut c = idx.cast_signed();
    while c > seed_len.cast_signed() {
        n += 1;
        c -= n;
    }

    n.cast_unsigned()
}

fn len_n(seed_len: usize, n: usize) -> usize {
    // each step n produces n characters
    // sum of 0..n = n(n+1)/2
    // so total len is seed_len + n(n+1)/2
    seed_len + n * (n + 1) / 2
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("inputs/day08.txt")?;
    let data = parse(&input)?;
    println!("part 1: {}", part1(&data));
    println!("part 2: {}", part2(&data));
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

    #[test]
    fn test_part2_example() {
        let params = parse(EXAMPLE).unwrap();
        let pwd = part2(&params);
        assert_eq!(pwd, "edebcaac");
    }

    #[test]
    fn test_find_n_11() {
        assert_eq!(find_n(5, 70), 11);
    }

    #[test]
    fn test_find_n_10() {
        assert_eq!(find_n(5, 60), 10);
    }
}
