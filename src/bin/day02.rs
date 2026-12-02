use std::{error::Error, fmt::Display, fs};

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
    let first_hop = Waypoint::Red.dist(data[0]);
    let program_dist: u32 = data
        .as_slice()
        .windows(2)
        .map(|w| if let [a, b] = w { a.dist(*b) } else { panic!() })
        .sum();

    first_hop + program_dist
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("inputs/day02.txt")?;
    let data = parse(input.trim())?;
    println!("part 1: {}", part1(&data));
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
}
