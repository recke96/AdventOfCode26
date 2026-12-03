use std::{error::Error, fs, ops::Not};

struct Grid {
    width: usize,
    height: usize,
    data: Vec<bool>,
}

impl Grid {
    fn get(&self, sx: isize, sy: isize) -> Option<bool> {
        if sx < 0 || sy < 0 {
            return None;
        }

        let x = sx.cast_unsigned();
        let y = sy.cast_unsigned();

        if x >= self.width || y >= self.height {
            return None;
        }

        let linear = y * self.width + x;
        Some(self.data[linear])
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
        for c in first_line.bytes() {
            data.push(c == b'#');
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

            for c in line.bytes() {
                data.push(c == b'#');
            }
        }

        Ok(Grid {
            width,
            height,
            data,
        })
    }
}

fn count_squares(grid: &Grid, tilted: bool) -> u32 {
    let max_side = grid.width.min(grid.height).cast_signed();
    let mut squares = 0u32;

    for ay in 0..grid.height.cast_signed() {
        for ax in 0..grid.width.cast_signed() {
            if grid.get(ax, ay).is_none_or(Not::not) {
                // starting point not a tree or not in grid - bail early
                continue;
            }

            // Find possible "sides" for the starting point
            for sy in 0..if tilted { max_side } else { 1 } {
                // If tilted we need to walk down else we stay in row
                for sx in 1..max_side - sy {
                    // For a square
                    // A-B
                    // | |
                    // D-C
                    // (sx, sy) is the vector AB
                    // BC is the same vector turned 90° (-sy, sx)
                    if grid.get(ax + sx, ay + sy).unwrap_or(false) // B
                        && grid.get(ax + sx - sy, ay + sy + sx).unwrap_or(false) // C (via B)
                        && grid.get(ax - sy, ay + sx).unwrap_or(false)
                    {
                        squares += 1;
                    }
                }
            }
        }
    }

    squares
}

fn part1(input: &Grid) -> u32 {
    count_squares(input, false)
}

fn part2(input: &Grid) -> u32 {
    count_squares(input, true)
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("inputs/day03.txt")?;
    let data = Grid::try_from(input.as_str())?;
    println!("part 1: {}", part1(&data));
    println!("part 2: {}", part2(&data));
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
            println!("Pt 1 Test:");
            print!("{input}");

            let grid = Grid::try_from(input).unwrap();
            let actual = part1(&grid);

            println!("got {actual} ({expected})\n");
            assert_eq!(actual, expected);
        }
    }

    #[test]
    fn part2_examples() {
        let examples = [
            ("#...#\n.....\n.....\n.....\n#...#\n", 1u32),
            (".#...\n....#\n.....\n#....\n...#.\n", 1u32),
            ("..#..\n.....\n#...#\n.....\n..#..\n", 1u32),
            (
                "....#..\n.......\n#......\n.......\n......#\n.......\n..#....\n",
                1u32,
            ),
            (
                "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#\n",
                6u32,
            ),
            (
                "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..\n",
                6u32,
            ),
            ("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n", 5u32),
            (
                "#######\n#######\n#######\n#######\n#######\n#######\n#######\n",
                196u32,
            ),
        ];

        for (input, expected) in examples {
            println!("Pt 2 Test:");
            print!("{input}");

            let grid = Grid::try_from(input).unwrap();
            let actual = part2(&grid);

            println!("got {actual} ({expected})\n");
            assert_eq!(actual, expected);
        }
    }
}
