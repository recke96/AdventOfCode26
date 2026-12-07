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

    fn sub(self, other: Coord) -> Coord {
        Coord {
            x: self.x - other.x,
            y: self.y - other.y,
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
        write!(f, "{},{}", self.x, self.y)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

type Input<'a> = HashMap<&'a str, Vec<LocationSpec<'a>>>;

fn parse(input: &str) -> Result<Input<'_>, Box<dyn Error>> {
    let mut specs = HashMap::<&str, Vec<_>>::new();

    for l in input.lines() {
        // instructions start with "<id> is "
        let (id, spec) = l.split_once(" is ").ok_or("not a spec")?;

        // absolute location "at x,y"
        if let Some(abs) = spec.strip_prefix("at ") {
            let (x_str, y_str) = abs.split_once(',').ok_or("failed to parse coordinates")?;
            let x = x_str.parse::<i64>()?;
            let y = y_str.parse::<i64>()?;

            specs.entry(id).or_default().push(Absolute(Coord { x, y }));
        }
        // midpoint location "between <id> and <id>"
        else if let Some(mid) = spec.strip_prefix("between ") {
            let (a_id, b_id) = mid.split_once(" and ").ok_or("failed to parse midpoint")?;

            specs.entry(id).or_default().push(Between(a_id, b_id));
        }
        // relative location "[+-]x,[+-]y from <id>"
        else if let Some((rel, from)) = spec.split_once(" from ") {
            let (x_str, y_str) = rel.split_once(',').ok_or("failed to parse coordinates")?;
            let x = x_str.parse::<i64>()?;
            let y = y_str.parse::<i64>()?;

            specs
                .entry(id)
                .or_default()
                .push(Relative(from, Coord { x, y }));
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

fn part2(input: &Input) -> Option<Coord> {
    let (&x_by_id, &x_by_spec) = input
        .iter()
        .flat_map(|(id, specs)| specs.iter().map(move |s| (id, s)))
        .find(|(_, s)| matches!(s, Relative("X", _) | Between("X", _) | Between(_, "X")))?;

    let mut memo = input.clone();
    let x_by_id_coords = find_coord(x_by_id, &mut memo)?;

    if let Relative(_, c) = x_by_spec {
        return Some(x_by_id_coords.sub(c));
    } else if let Between(a, b) = x_by_spec {
        let other = if a == "X" { b } else { a };
        let other_coords = find_coord(other, &mut memo)?;

        return Some(x_by_id_coords.add(x_by_id_coords.sub(other_coords)));
    }

    None
}

fn find_coord<'a>(id: &'a str, specs: &mut Input<'a>) -> Option<Coord> {
    if let Some(id_specs) = specs.get(id) {
        // "Happy" path - coordinates are directly spec'd

        if let Some(Absolute(coord)) = id_specs.iter().find(|s| matches!(s, Absolute(_))) {
            return Some(*coord);
        }

        for spec in id_specs.clone() {
            if let Some(coord) = match spec {
                Absolute(coord) => return Some(coord),
                Relative(to, rel_coord) => find_coord(to, specs).map(|c| c.add(rel_coord)),
                Between(a, b) => find_coord(a, specs)
                    .zip(find_coord(b, specs))
                    .map(|(ac, bc)| ac.midpoint(bc)),
            } {
                specs.entry(id).or_default().push(Absolute(coord));
                return Some(coord);
            }
        }

        return None;
    }

    // indirectly spec'd
    let indirect_specs = specs
        .iter()
        .flat_map(|(id, specs)| specs.iter().map(move |s| (*id, *s)))
        .filter(|(_, s)| match s {
            Absolute(_) => false,
            Relative(a, _) => *a == id,
            Between(a, b) => *a == id || *b == id,
        })
        .collect::<Vec<_>>();

    for (indirect_by, indirect_spec) in indirect_specs {
        let indirect_by_coords = find_coord(indirect_by, specs)?;

        let coord = if let Relative(_, c) = indirect_spec {
            indirect_by_coords.sub(c)
        } else if let Between(a, b) = indirect_spec {
            let other = if a == id { b } else { a };
            let other_coords = find_coord(other, specs)?;

            indirect_by_coords.add(indirect_by_coords.sub(other_coords))
        } else {
            continue;
        };

        specs.entry(id).or_default().push(Absolute(coord));
        return Some(coord);
    }

    None
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("inputs/day07.txt")?;
    let data = parse(&input)?;
    println!("part 1: {}", part1(&data).ok_or("couldn't find SHOVEL")?);
    println!(
        "part 2: {}",
        part2(&data).ok_or("couldn't find X hidden in spec")?
    );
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
        assert_eq!(*result, vec![Absolute(Coord { x: 10606, y: 13707 })]);
    }

    #[test]
    fn test_parse_rel() {
        let map = parse("B is +17,-161 from A").expect("to be able to parse");
        let result = map.get("B").expect("B to be in result");
        assert_eq!(*result, vec![Relative("A", Coord { x: 17, y: -161 })]);
    }

    #[test]
    fn test_parse_between() {
        let map = parse("SHOVEL is between F and C").expect("to be able to parse");
        let result = map.get("SHOVEL").expect("SHOVEL to be in result");
        assert_eq!(*result, vec![Between("F", "C")]);
    }

    #[test]
    fn test_part1_example() {
        let map = parse(EXAMPLE).expect("to be able to parse");
        let result = part1(&map);
        assert_eq!(result, Some(Coord { x: 10185, y: 13797 }));
    }
}
