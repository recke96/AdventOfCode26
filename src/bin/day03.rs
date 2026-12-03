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

fn part1(input: &Grid) -> u32 {
    let mut squares = 0u32;

    for ay in 0..input.height {
        for ax in 0..input.width {
            if !input[(ax, ay)] {
                continue;
            }

            let max_square_side = min(input.width - ax, input.height - ay);
            for s in 1..max_square_side {
                if input[(ax + s, ay)] && input[(ax, ay + s)] && input[(ax + s, ay + s)] {
                    squares += 1;
                }
            }
        }
    }

    squares
}

fn part2(input: &Grid) -> u32 {
    let mut squares = 0u32;

    for ay in 0..input.height {
        for ax in 0..input.width {
            if !input[(ax, ay)] {
                continue;
            }

            let max_side = min(input.width, input.height);
            for (sx, sy) in (1..max_side).flat_map(|l| (0..l).map(move |a| (l - a, a))) {
                let bx = ax + sx;
                let by = ay + sy;

                if bx >= input.width || by >= input.height || bx < sy {
                    continue;
                }
                let cx = bx - sy;
                let cy = by + sx;

                if cx >= input.width || cy >= input.height || cx < sx || cy < sy {
                    continue;
                }

                let dx = cx - sx;
                let dy = cy - sy;

                if dx >= input.width || dy >= input.height {
                    continue;
                }

                if input[(bx, by)] && input[(cx, cy)] && input[(dx, dy)] {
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
