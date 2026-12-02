use std::{collections::HashMap, error::Error, fmt::Display, fs};

#[derive(Debug, Clone, Copy, Eq, Hash, PartialEq)]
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

impl Display for Waypoint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Waypoint::Red => "r",
                Waypoint::Orange => "o",
                Waypoint::Yellow => "y",
                Waypoint::Green => "g",
                Waypoint::Blue => "b",
                Waypoint::Violet => "v",
            }
        )
    }
}

impl Waypoint {
    #[allow(clippy::cast_sign_loss)] // Values can't go below -5 and the +6 ensurs result is positive
    fn dist(self, next: Waypoint) -> u32 {
        match (next as i32) - (self as i32) {
            d @ ..=0 => (d + 6) as u32,
            d => d as u32,
        }
    }

    fn from_char(c: char) -> Result<Waypoint, String> {
        match c.to_ascii_lowercase() {
            'r' => Ok(Waypoint::Red),
            'o' => Ok(Waypoint::Orange),
            'y' => Ok(Waypoint::Yellow),
            'g' => Ok(Waypoint::Green),
            'b' => Ok(Waypoint::Blue),
            'v' => Ok(Waypoint::Violet),
            other => Err(format!("Expected one of \'roygbv\', but got {other}")),
        }
    }
}

fn parse(input: &str) -> Result<Input, String> {
    input.chars().map(Waypoint::from_char).collect()
}

fn part1(data: &Input) -> u32 {
    let mut current = &Waypoint::Red;
    let mut distance_travelled = 0u32;

    for next in data {
        distance_travelled += current.dist(*next);
        current = next;
    }

    distance_travelled
}

fn part2(data: &Input) -> u32 {
    let mut available = HashMap::<Waypoint, u32>::new();
    for waypoint in data {
        *available.entry(*waypoint).or_default() += 1;
    }

    let mut distance_optimized = 0u32;
    let mut current_opt = Some(Waypoint::Red);
    while let Some(current) = current_opt {
        let mut best: Option<(Waypoint, u32)> = None;

        for candidate in [
            Waypoint::Red,
            Waypoint::Orange,
            Waypoint::Yellow,
            Waypoint::Green,
            Waypoint::Blue,
            Waypoint::Violet,
        ] {
            if *available.entry(candidate).or_default() == 0 {
                // skip unavailable
                continue;
            }

            let current_dist = current.dist(candidate);
            if let Some((_, best_dist)) = best
                && current_dist <= best_dist
            {
                // skip closer than best
                continue;
            }

            best = Some((candidate, current_dist));
        }

        if let Some((next, next_dist)) = best {
            available.entry(next).and_modify(|c| *c -= 1);
            distance_optimized += next_dist;
            current_opt = Some(next);
        } else {
            current_opt = None;
        }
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
