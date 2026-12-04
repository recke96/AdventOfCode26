use aoc_26::Color;
use std::{error::Error, fs};

type Input = Vec<Color>;

#[allow(clippy::cast_sign_loss)] // Values can't go below -5 and the +6 ensurs result is positive
fn dist(from: Color, to: Color) -> u32 {
    match (to as i16) - (from as i16) {
        d @ ..=0 => (d + 6) as u32,
        d => d as u32,
    }
}

fn parse(input: &str) -> Result<Input, <Color as TryFrom<char>>::Error> {
    input.chars().map(Color::try_from).collect()
}

fn part1(data: &[Color]) -> u32 {
    let mut current = Color::Red;
    let mut distance_travelled = 0u32;

    for &next in data {
        distance_travelled += dist(current, next);
        current = next;
    }

    distance_travelled
}

fn part2(data: &[Color]) -> u32 {
    let mut available = [0u32; 6];
    for &waypoint in data {
        available[waypoint as usize] += 1;
    }

    let mut current = Color::Red;
    let mut distance_optimized = 0u32;

    while let Some((next, next_dist)) = Color::ALL
        .into_iter()
        .filter(|&w| available[w as usize] > 0)
        .map(|w| (w, dist(current, w)))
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
            (Color::Red, Color::Orange, 1u32),
            (Color::Orange, Color::Blue, 3u32),
            (Color::Blue, Color::Blue, 6u32),
            (Color::Blue, Color::Violet, 1u32),
            (Color::Violet, Color::Blue, 5u32),
        ];
        for (start, next, expected) in examples {
            assert_eq!(dist(start, next), expected);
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
