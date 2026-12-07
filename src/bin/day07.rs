use std::{collections::HashMap, error::Error, fmt::Display, fs};

use crate::LocationSpec::{Absolute, Between, Relative};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Coord {
    x: i64,
    y: i64,
}

impl Coord {
    fn add(self, other: Coord) -> Coord {
        Coord {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }

    fn midpoint(self, other: Coord) -> Coord {
        Coord {
            x: self.x.midpoint(other.x),
            y: self.y.midpoint(other.y),
        }
    }
}

impl Display for Coord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum LocationSpec<'a> {
    Absolute(Coord),
    Relative(&'a str, Coord),
    Between(&'a str, &'a str),
}

impl Display for LocationSpec<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Absolute(coord) => write!(f, "at {coord}"),
            Relative(from, coord) => write!(f, "{coord} from {from}"),
            Between(a, b) => write!(f, "between {a} and {b}"),
        }
    }
}

type Input<'a> = HashMap<&'a str, LocationSpec<'a>>;

fn parse(input: &str) -> Result<Input<'_>, Box<dyn Error>> {
    let mut specs = HashMap::new();

    for l in input.lines() {
        // instructions start with "<id> is "
        let (id, spec) = l.split_once(" is ").ok_or("not a spec")?;

        // absolute location "at x,y"
        if let Some(abs) = spec.strip_prefix("at ") {
            let (x_str, y_str) = abs.split_once(',').ok_or("failed to parse coordinates")?;
            let x = x_str.parse::<i64>()?;
            let y = y_str.parse::<i64>()?;

            specs.insert(id, Absolute(Coord { x, y }));
        }
        // midpoint location "between <id> and <id>"
        else if let Some(mid) = spec.strip_prefix("between ") {
            let (a_id, b_id) = mid.split_once(" and ").ok_or("failed to parse midpoint")?;

            specs.insert(id, Between(a_id, b_id));
        }
        // relative location "[+-]x,[+-]y from <id>"
        else if let Some((rel, from)) = spec.split_once(" from ") {
            let (x_str, y_str) = rel.split_once(',').ok_or("failed to parse coordinates")?;
            let x = x_str.parse::<i64>()?;
            let y = y_str.parse::<i64>()?;

            specs.insert(id, Relative(from, Coord { x, y }));
        } else {
            Err(format!("unexpected location spec '{spec}'"))?;
        }
    }

    Ok(specs)
}

fn part1(input: &Input) -> Option<Coord> {
    let mut memo = input.clone();
    find_coord("SHOVEL", &mut memo)
}

fn find_coord<'a>(id: &'a str, specs: &mut Input<'a>) -> Option<Coord> {
    let spec = specs.get(id)?.clone();

    match spec {
        Absolute(coord) => Some(coord),
        Relative(to, rel_coord) => {
            let to_coord = find_coord(to, specs)?;
            let coord = to_coord.add(rel_coord);
            specs.insert(id, Absolute(coord));
            Some(coord)
        }
        Between(a, b) => {
            let a_coord = find_coord(a, specs)?;
            let b_coord = find_coord(b, specs)?;
            let coord = a_coord.midpoint(b_coord);
            specs.insert(id, Absolute(coord));
            Some(coord)
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("inputs/day07.txt")?;
    let data = parse(&input)?;
    println!("part 1: {}", part1(&data).ok_or("couldn't find SHOVEL")?);
    // println!("part 2: {}", part2(&data));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "A is at 10606,13707\nB is +17,-161 from A\nC is -91,+60 from D\nE is at 10379,13888\nG is +0,-0 from H\nSHOVEL is between F and C\nF is at 9960,13817\nD is between E and B\n";

    #[test]
    fn test_parse_abs() {
        let map = parse("A is at 10606,13707").expect("to be able to parse");
        let result = map.get("A").expect("A to be in result");
        assert_eq!(*result, Absolute(Coord { x: 10606, y: 13707 }));
    }

    #[test]
    fn test_parse_rel() {
        let map = parse("B is +17,-161 from A").expect("to be able to parse");
        let result = map.get("B").expect("B to be in result");
        assert_eq!(*result, Relative("A", Coord { x: 17, y: -161 }));
    }

    #[test]
    fn test_parse_between() {
        let map = parse("SHOVEL is between F and C").expect("to be able to parse");
        let result = map.get("SHOVEL").expect("SHOVEL to be in result");
        assert_eq!(*result, Between("F", "C"));
    }

    #[test]
    fn test_part1_example() {
        let map = parse(EXAMPLE).expect("to be able to parse");
        let result = part1(&map);
        assert_eq!(result, Some(Coord { x: 10185, y: 13797 }));
    }
}
