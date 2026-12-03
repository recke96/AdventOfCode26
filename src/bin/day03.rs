use std::{cmp::min, error::Error, fs, ops::Index};

struct Grid {
    width: usize,
    height: usize,
    data: Vec<bool>,
}

impl Index<(usize, usize)> for Grid {
    type Output = bool;

    fn index(&self, index: (usize, usize)) -> &Self::Output {
        let (x, y) = index;
        let linear = y * self.width + x;
        &self.data[linear]
    }
}

impl TryFrom<&str> for Grid {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let mut height = 0usize;
        let mut data = Vec::<bool>::new();

        let mut iter = value.lines();

        let first_line = iter.next().ok_or("expected at least 1 line, got 0")?;

        height += 1;
        let width = first_line.len();
        for c in first_line.chars() {
            data.push(c == '#');
        }

        for line in iter {
            if line.is_empty() {
                break;
            }

            height += 1;
            if line.len() != width {
                return Err(format!(
                    "expected uniform width, but line {height} is {} (expected {width})",
                    line.len()
                ));
            }

            for c in line.chars() {
                data.push(c == '#');
            }
        }

        Ok(Grid {
            width,
            height,
            data,
        })
    }
}

fn part1(input: &Grid) -> u32 {
    let mut squares = 0u32;

    for i in 0..input.width {
        for j in 0..input.height {
            if !input[(i, j)] {
                continue;
            }

            let max_square_side = min(input.width - i, input.height - j);
            for s in 1..max_square_side {
                if input[(i + s, j)] && input[(i, j + s)] && input[(i + s, j + s)] {
                    squares += 1;
                }
            }
        }
    }

    squares
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("inputs/day03.txt")?;
    let data = Grid::try_from(input.as_str())?;
    println!("part 1: {}", part1(&data));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_examples() {
        let examples = [
            ("#...#\n.....\n.....\n.....\n#...#\n", 1u32),
            (".#..#\n.....\n.....\n.#..#\n.....\n", 1u32),
            (".....\n.....\n.##..\n.##..\n.....\n", 1u32),
            ("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n", 1u32),
            ("#..#\n.##.\n.##.\n#..#\n", 2u32),
            ("#...#\n.....\n..#.#\n.....\n#.#.#\n", 2u32),
            (
                "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#\n",
                2u32,
            ),
            (".##..\n.##.#\n.....\n#.##.\n..##.\n", 2u32),
            ("#.#.#\n.....\n#.#.#\n.....\n#.#.#\n", 5u32),
            ("#####\n#####\n#####\n#####\n#####\n", 30u32),
        ];

        for (input, expected) in examples {
            println!("Test:");
            print!("{input}");

            let grid = Grid::try_from(input).unwrap();
            let actual = part1(&grid);

            println!("got {actual} ({expected})\n");
            assert_eq!(actual, expected);
        }
    }
}
