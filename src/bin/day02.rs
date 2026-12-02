use std::{error::Error, fs};

#[derive(Debug, Clone, Copy)]
#[repr(u8)]
enum Waypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

type Input = Vec<Waypoint>;

impl Waypoint {
    const ALL: [Waypoint; 6] = [
        Waypoint::Red,
        Waypoint::Orange,
        Waypoint::Yellow,
        Waypoint::Green,
        Waypoint::Blue,
        Waypoint::Violet,
    ];

    #[allow(clippy::cast_sign_loss)] // Values can't go below -5 and the +6 ensurs result is positive
    fn dist(self, next: Waypoint) -> u32 {
        match (next as i16) - (self as i16) {
            d @ ..=0 => (d + 6) as u32,
            d => d as u32,
        }
    }
}

impl TryFrom<char> for Waypoint {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value.to_ascii_lowercase() {
            'r' => Ok(Waypoint::Red),
            'o' => Ok(Waypoint::Orange),
            'y' => Ok(Waypoint::Yellow),
            'g' => Ok(Waypoint::Green),
            'b' => Ok(Waypoint::Blue),
            'v' => Ok(Waypoint::Violet),
            other => Err(format!("Expected one of 'roygbv', but got '{other:?}'")),
        }
    }
}

fn parse(input: &str) -> Result<Input, <Waypoint as TryFrom<char>>::Error> {
    input.chars().map(Waypoint::try_from).collect()
}

fn part1(data: &[Waypoint]) -> u32 {
    let mut current = Waypoint::Red;
    let mut distance_travelled = 0u32;

    for &next in data {
        distance_travelled += current.dist(next);
        current = next;
    }

    distance_travelled
}

fn part2(data: &[Waypoint]) -> u32 {
    let mut available = [0u32; 6];
    for &waypoint in data {
        available[waypoint as usize] += 1;
    }

    let mut current = Waypoint::Red;
    let mut distance_optimized = 0u32;

    while let Some((next, next_dist)) = Waypoint::ALL
        .into_iter()
        .filter(|&w| available[w as usize] > 0)
        .map(|w| (w, current.dist(w)))
        .max_by_key(|t| t.1)
    {
        available[next as usize] -= 1;
        distance_optimized += next_dist;
        current = next;
    }

    distance_optimized
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("inputs/day02.txt")?;
    let data = parse(input.trim())?;
    println!("part 1: {}", part1(&data));
    println!("part 2: {}", part2(&data));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dist_works() {
        let examples = [
            (Waypoint::Red, Waypoint::Orange, 1u32),
            (Waypoint::Orange, Waypoint::Blue, 3u32),
            (Waypoint::Blue, Waypoint::Blue, 6u32),
            (Waypoint::Blue, Waypoint::Violet, 1u32),
            (Waypoint::Violet, Waypoint::Blue, 5u32),
        ];
        for (start, next, expected) in examples {
            assert_eq!(start.dist(next), expected);
        }
    }

    #[test]
    fn part1_examples() {
        let examples = [
            ("obbvb", 16u32),
            ("roygbv", 11u32),
            ("vbgyor", 30u32),
            ("vvvvvv", 35u32),
        ];

        for (input, expected) in examples {
            let data = parse(input).unwrap();
            assert_eq!(part1(&data), expected);
        }
    }

    #[test]
    fn part2_examples() {
        let examples = [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];
        for (input, expected) in examples {
            let data = parse(input).unwrap();
            assert_eq!(part2(&data), expected);
        }
    }
}
