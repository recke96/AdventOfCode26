use std::{collections::HashMap, error::Error, fs, mem::swap};

#[derive(Eq, Hash, PartialEq, Debug)]
struct Id(u32);

type Input = HashMap<Id, u32>;

fn parse(input: &str) -> Result<Input, std::num::ParseIntError> {
    let mut counts: HashMap<Id, u32> = HashMap::new();
    for l in input.lines() {
        let id = l.trim().parse().map(Id)?;
        *counts.entry(id).or_insert(0) += 1
    }

    Ok(counts)
}

fn find3<F: Fn(&u32, &u32) -> bool>(data: &Input, initial: u32, predicate: F) -> u32 {
    let mut a = (&Id(0), &initial);
    let mut b = (&Id(0), &initial);
    let mut c = (&Id(0), &initial);

    for tuple in data.iter() {
        if predicate(tuple.1, c.1) {
            c = tuple;
        } else {
            // short circuit the most common case
            continue;
        }
        if predicate(c.1, b.1) {
            swap(&mut c, &mut b);
        }
        if predicate(b.1, a.1) {
            swap(&mut b, &mut a);
        }
    }

    a.0.0 * b.0.0 * c.0.0
}

fn part1(data: &Input) -> u32 {
    find3(data, 0, |a, b| a > b)
}

fn part2(data: &Input) -> u32 {
    find3(data, u32::MAX, |a, b| a < b)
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
