use std::{error::Error, fs};

use crate::{
    Condition::{Gt, Lt},
    Instruction::{PlusX, XMinus},
};

#[derive(Debug, Clone, Copy)]
#[repr(u8)]
enum Condition {
    Lt(i64),
    Gt(i64),
}

impl Condition {
    fn applies(self, acc: i64) -> bool {
        match self {
            Condition::Lt(y) => acc < y,
            Condition::Gt(y) => acc > y,
        }
    }
}

#[derive(Debug, Clone, Copy)]
#[repr(u8)]
enum Instruction {
    PlusX(i64, Option<Condition>),
    XMinus(i64, Option<Condition>),
}

impl Instruction {
    fn apply(self, acc: i64) -> i64 {
        match self {
            PlusX(x, cond) if cond.is_none_or(|c| c.applies(acc)) => acc + x,
            XMinus(x, cond) if cond.is_none_or(|c| c.applies(acc)) => x - acc,
            _ => acc,
        }
    }
}

fn parse(input: &str) -> Result<Vec<Instruction>, Box<dyn Error>> {
    let mut instructions = vec![];

    for line in input.lines() {
        let s = line
            .strip_prefix("acc = ")
            .ok_or("expected prefix 'acc = '")?;

        let (i, c) = s.rsplit_once(" if acc ").unwrap_or((s, ""));

        let cond = match c.as_bytes() {
            [b'<', y @ ..] => Some(Lt(from_ascii_digits(y)?)),
            [b'>', y @ ..] => Some(Gt(from_ascii_digits(y)?)),
            _ => None,
        };

        let instr = match i.as_bytes() {
            [b'a', b'c', b'c', b' ', b'+', x @ ..] => PlusX(from_ascii_digits(x)?, cond),
            [x @ .., b'-', b' ', b'a', b'c', b'c'] => XMinus(from_ascii_digits(x)?, cond),
            _ => Err(format!("unknown instruction '{i}'"))?,
        };

        instructions.push(instr);
    }

    Ok(instructions)
}

fn from_ascii_digits(b: &[u8]) -> Result<i64, Box<dyn Error>> {
    let str = str::from_utf8(b)?.trim();
    str::parse(str)
        .map_err(Into::into)
        .inspect_err(|_| println!("failed to parse '{str}'"))
}

fn part1(input: &[Instruction]) -> i64 {
    let mut acc = 2026;

    for i in input {
        acc = i.apply(acc);
    }

    acc
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("inputs/day11.txt")?;
    let instructions = parse(&input)?;
    println!("part 1: {}", part1(&instructions));
    // println!("part 2: {}", part2(&mut data.clone()));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

    #[test]
    fn test_part1_example() {
        let instructions = parse(EXAMPLE).unwrap();
        let result = part1(&instructions);
        assert_eq!(result, 3545);
    }
}
