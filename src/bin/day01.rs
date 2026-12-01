use std::{collections::HashMap, error::Error, fs};

type Input = Vec<u32>;

fn parse(input: &str) -> Result<Input, std::num::ParseIntError> {
    input.lines().map(|l| l.trim().parse()).collect()
}

fn part1(data: &Input) -> u32 {
    let mut counts: HashMap<u32, u32> = HashMap::new();
    for id in data.iter() {
        *counts.entry(*id).or_insert(0) += 1
    }

    let mut a: (&u32, &u32) = (&0, &0);
    let mut b: (&u32, &u32) = (&0, &0);
    let mut c: (&u32, &u32) = (&0, &0);

    for tuple in counts.iter() {
        match tuple.1 {
            x if x > a.1 => {
                c = b;
                b = a;
                a = tuple
            }
            x if x > b.1 => {
                c = b;
                b = tuple;
            }
            x if x > c.1 => c = tuple,
            _ => {}
        }
    }

    a.0 * b.0 * c.0
}

fn part2(data: &Input) -> u32 {
    let mut counts: HashMap<u32, u32> = HashMap::new();
    for id in data.iter() {
        *counts.entry(*id).or_insert(0) += 1
    }

    let mut a: (&u32, &u32) = (&0, &u32::MAX);
    let mut b: (&u32, &u32) = (&0, &u32::MAX);
    let mut c: (&u32, &u32) = (&0, &u32::MAX);

    for tuple in counts.iter() {
        match tuple.1 {
            x if x < a.1 => {
                c = b;
                b = a;
                a = tuple
            }
            x if x < b.1 => {
                c = b;
                b = tuple;
            }
            x if x < c.1 => c = tuple,
            _ => {}
        }
    }

    a.0 * b.0 * c.0
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("inputs/day01.txt")?;
    let data = parse(&input)?;
    println!("part 1: {}", part1(&data));
    println!("part 2: {}", part2(&data));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn part1_example() {
        let data = parse(EXAMPLE).unwrap();
        assert_eq!(part1(&data), 186276);
    }

    #[test]
    fn part2_example() {
        let data = parse(EXAMPLE).unwrap();
        assert_eq!(part2(&data), 193050);
    }
}
