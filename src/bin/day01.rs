use std::{cmp::Ordering, collections::HashMap, error::Error, fs};

#[derive(Eq, Hash, PartialEq, PartialOrd, Ord, Copy, Clone, Debug)]
struct Id(u32);

#[derive(Eq, Hash, PartialEq, PartialOrd, Ord, Debug)]
struct FreqId {
    f: u32,
    id: Id,
}

type Input = Vec<FreqId>;

fn parse(input: &str) -> Result<Input, std::num::ParseIntError> {
    let mut counts: HashMap<Id, u32> = HashMap::new();
    for l in input.lines() {
        let id = l.trim().parse().map(Id)?;
        *counts.entry(id).or_default() += 1;
    }

    Ok(counts
        .into_iter()
        .map(|(k, v)| FreqId { id: k, f: v })
        .collect())
}

fn top3(data: &Input, order: Ordering) -> Result<[Id; 3], &'static str> {
    let mut iter = data.iter();

    let mut top = [
        iter.next().ok_or("expected >=3, got 0")?,
        iter.next().ok_or("expected >=3, got 1")?,
        iter.next().ok_or("expected >=3, got 2")?,
    ];

    top.sort();
    if order == Ordering::Greater {
        top.reverse(); // brings the greates value to idx 0
    }

    for tuple in iter {
        if tuple.cmp(top[2]) != order {
            // doesn't "beat" top 3 - skipping
            continue;
        }
        top[2] = tuple;
        if top[2].cmp(top[1]) == order {
            top.swap(2, 1);
        }
        if top[1].cmp(top[0]) == order {
            top.swap(1, 0);
        }
    }

    Ok(top.map(|f| f.id))
}

fn part1(data: &Input) -> Result<u32, &str> {
    let [a, b, c] = top3(data, Ordering::Greater)?;
    Ok(a.0 * b.0 * c.0)
}

fn part2(data: &Input) -> Result<u32, &str> {
    let [a, b, c] = top3(data, Ordering::Less)?;
    Ok(a.0 * b.0 * c.0)
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("inputs/day01.txt")?;
    let data = parse(&input)?;
    println!("part 1: {}", part1(&data)?);
    println!("part 2: {}", part2(&data)?);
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
        assert_eq!(part1(&data).unwrap(), 186_276);
    }

    #[test]
    fn part2_example() {
        let data = parse(EXAMPLE).unwrap();
        assert_eq!(part2(&data).unwrap(), 193_050);
    }
}
