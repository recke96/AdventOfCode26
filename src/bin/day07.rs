use std::{
    collections::{HashMap, HashSet},
    error::Error,
    fmt::Display,
    fs,
    iter::once,
};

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

type Solution<'a> = HashMap<&'a str, Coord>;

fn solve<'a>(specs: &Input<'a>) -> Solution<'a> {
    let mut solved = HashMap::<&str, Coord>::new();

    loop {
        let solved_before = solved.len();

        for (&id, id_specs) in specs {
            for &spec in id_specs {
                let me = solved.get(id).copied();

                let found = match spec {
                    Absolute(c) => Some((id, c)),
                    Relative(from, by) => match (me, solved.get(from).copied()) {
                        (None, Some(c_from)) => Some((id, c_from.add(by))), // we are not yet solved, but can solve by offset
                        (Some(c_me), None) => Some((from, c_me.sub(by))), // we are solved, but from not -> can solve for from
                        (Some(c_me), Some(c_from)) => {
                            debug_assert_eq!(c_me, c_from.add(by));
                            None
                        }
                        _ => None,
                    },
                    Between(a, b) => match (me, solved.get(a).copied(), solved.get(b).copied()) {
                        (None, Some(c_a), Some(c_b)) => Some((id, c_a.midpoint(c_b))), // we are not yet solved, but can solve by a-b
                        (Some(c_me), None, Some(c_b)) => Some((a, c_me.add(c_me.sub(c_b)))), // solve for c_a
                        (Some(c_me), Some(c_a), None) => Some((b, c_me.add(c_me.sub(c_a)))), // solve for c_b
                        (Some(c_me), Some(c_a), Some(c_b)) => {
                            debug_assert_eq!(c_me, c_a.midpoint(c_b));
                            None
                        }
                        _ => None,
                    },
                };

                if let Some((id_found, c_found)) = found {
                    solved.insert(id_found, c_found);
                }
            }
        }

        if solved.len() == solved_before {
            // No new solutions found - return
            return solved;
        }
    }
}

fn part1(input: &Solution) -> Option<Coord> {
    input.get("SHOVEL").copied()
}

fn part2(input: &Solution) -> Option<Coord> {
    input.get("X").copied()
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("inputs/day07.txt")?;
    let data = parse(&input)?;
    let solution = solve(&data);

    let all_ids = data
        .iter()
        .flat_map(|(&id, specs)| {
            once(id).chain(specs.iter().flat_map(|&s| match s {
                Absolute(_) => vec![],
                Relative(a, _) => vec![a],
                Between(a, b) => vec![a, b],
            }))
        })
        .collect::<HashSet<_>>();

    for unknown in all_ids.into_iter().filter(|id| !solution.contains_key(id)) {
        println!("no solution for {unknown}");
    }

    println!(
        "part 1: {}",
        part1(&solution).ok_or("couldn't find SHOVEL")?
    );
    println!("part 2: {}", part2(&solution).ok_or("couldn't find X")?);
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
        let solution = solve(&map);
        let result = part1(&solution);
        assert_eq!(result, Some(Coord { x: 10185, y: 13797 }));
    }
}
