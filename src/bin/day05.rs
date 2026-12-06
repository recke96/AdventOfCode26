use std::{collections::HashSet, error::Error, fs, str::FromStr};

use crate::Action::{Append, Backspace, Divide, Multiply, Octal, Replace};

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
enum Action {
    Append(String),
    Multiply(u32),
    Divide(u32),
    Replace(String, String),
    Octal(),
    Backspace(),
}

impl Action {
    fn apply(&self, value: &str) -> String {
        match self {
            Append(a) if value == "0" => a.clone(),
            Append(a) => format!("{value}{a}"),
            Multiply(f) => value.parse::<u32>().map(|v| format!("{}", v * f)).unwrap(),
            Divide(q) => value.parse::<u32>().map(|v| format!("{}", v / q)).unwrap(),
            Replace(from, to) => value.replace(from.as_str(), to.as_str()),
            Octal() => value.parse::<u32>().map(|v| format!("{v:o}")).unwrap(),
            Backspace() if value.len() == 1 => "0".to_string(),
            Backspace() => value[0..value.len() - 1].to_string(),
        }
    }
}

impl FromStr for Action {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let action = s
            .strip_circumfix('[', ']')
            .ok_or("not a button action".to_string())?;

        match action.as_bytes() {
            [b'*', a @ ..] if all_digits(a) => Ok(Multiply(from_ascii_digits(a))),
            [b'/', a @ ..] if all_digits(a) => Ok(Divide(from_ascii_digits(a))),
            [b'o', b'c', b't'] => Ok(Octal()),
            [b'b', b'k', b's', b'p'] => Ok(Backspace()),
            _ if let Some((a, b)) = action.split_once("->") => {
                Ok(Replace(a.to_string(), b.to_string()))
            }
            a if all_digits(a) => str::from_utf8(a)
                .map(str::to_string)
                .map(Append)
                .map_err(|e| format!("{e}")),
            _ => Err(format!("unkown button action [{action}]")),
        }
    }
}

fn all_digits(b: &[u8]) -> bool {
    b.iter().all(u8::is_ascii_digit)
}

fn from_ascii_digits(b: &[u8]) -> u32 {
    b.iter()
        .map(|&c| u32::from(c - b'0'))
        .fold(0, |num, d| (num * 10) + d)
}

type Input = Vec<Action>;

fn parse(input: &str) -> Result<Input, String> {
    input.split_ascii_whitespace().map(str::parse).collect()
}

fn part1(input: &Input) -> u32 {
    let mut sum = 0;
    let mut seen = HashSet::new();

    let mut sum_unseen = |a: &[&Action]| {
        let out = a.iter().fold("0".to_string(), |v, a| a.apply(&v));
        let num = str::parse::<u32>(&out).unwrap();
        if seen.insert(num) {
            sum += num;
        }
    };

    // single action
    for i in input {
        sum_unseen(&[i]);
    }

    // two actions
    for i in input {
        for j in input {
            sum_unseen(&[i, j]);
        }
    }

    // three actions
    for i in input {
        for j in input {
            for k in input {
                sum_unseen(&[i, j, k]);
            }
        }
    }

    sum
}

fn part2(input: &Input) -> u32 {
    let mut discovered = Vec::<(String, &Action)>::new();

    for action in input {
        discovered.push(("0".to_string(), action));
    }

    let mut sum = 0;
    let mut seen = HashSet::<u32>::new();

    while let Some((value, action)) = discovered.pop() {
        let result = action.apply(&value);
        if result.len() > 4 {
            // Actions with a result longer than 4 produce the previous result,
            // since the previous result is already seen we can just continue
            continue;
        }

        let num = str::parse::<u32>(&result).unwrap();
        if seen.insert(num) {
            sum += num;
            for action in input {
                discovered.push((result.clone(), action));
            }
        }
    }

    sum
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("inputs/day05.txt")?;
    let data = parse(&input)?;
    println!("part 1: {}", part1(&data));
    println!("part 2: {}", part2(&data));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_append_zero() {
        assert_eq!(Action::Append("3".to_string()).apply("0"), "3");
    }

    #[test]
    fn test_append_value() {
        assert_eq!(Action::Append("3".to_string()).apply("3"), "33");
    }

    #[test]
    fn test_multiply_zero() {
        assert_eq!(Action::Multiply(11).apply("0"), "0");
    }

    #[test]
    fn test_multiply_value() {
        assert_eq!(Action::Multiply(11).apply("123"), "1353");
    }

    #[test]
    fn test_divide_once() {
        assert_eq!(Action::Divide(7).apply("118"), "16");
    }

    #[test]
    fn test_divide_twice() {
        let divide = Action::Divide(7);
        let once = divide.apply("118");
        assert_eq!(divide.apply(&once), "2");
    }

    #[test]
    fn test_replace_value() {
        assert_eq!(
            Action::Replace("1".to_string(), "8".to_string()).apply("101"),
            "808"
        );
    }

    #[test]
    fn test_replace_zero() {
        assert_eq!(
            Action::Replace("0".to_string(), "8".to_string()).apply("0"),
            "8"
        );
    }

    #[test]
    fn test_octal_once() {
        assert_eq!(Action::Octal().apply("123"), "173");
    }

    #[test]
    fn test_octal_twice() {
        let octal = Action::Octal();
        let once = octal.apply("123");
        assert_eq!(octal.apply(&once), "255");
    }

    #[test]
    fn test_backspace_once() {
        assert_eq!(Action::Backspace().apply("26"), "2");
    }

    #[test]
    fn test_backspace_twice() {
        let backspace = Action::Backspace();
        let once = backspace.apply("26");
        assert_eq!(backspace.apply(&once), "0");
    }

    #[test]
    fn test_part1_example() {
        let input = parse("[9] [*9] [/2] [1->9] [oct] [bksp]").unwrap();
        assert_eq!(part1(&input), 4268);
    }

    #[test]
    fn test_part2_example() {
        let input = parse("[9] [*9] [/2] [1->9] [oct] [bksp]").unwrap();
        assert_eq!(part2(&input), 35_332_647);
    }
}
