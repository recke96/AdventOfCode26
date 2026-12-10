use std::{error::Error, fmt::Display, fs};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
enum Tile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    BottomRight,
    BottomLeft,
    TopRight,
    TopLeft,
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Tile::Obstruction => '#',
                Tile::Damaged => '.',
                Tile::Vertical => '|',
                Tile::Horizontal => '-',
                Tile::BottomRight => 'F',
                Tile::BottomLeft => '7',
                Tile::TopRight => 'L',
                Tile::TopLeft => 'J',
            }
        )
    }
}

impl TryFrom<char> for Tile {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Tile::Obstruction),
            '.' => Ok(Tile::Damaged),
            '|' => Ok(Tile::Vertical),
            '-' => Ok(Tile::Horizontal),
            'F' => Ok(Tile::BottomRight),
            '7' => Ok(Tile::BottomLeft),
            'L' => Ok(Tile::TopRight),
            'J' => Ok(Tile::TopLeft),
            t => Err(format!("unknown tile '{t}'")),
        }
    }
}

#[derive(Debug, Clone)]
struct Grid {
    width: usize,
    height: usize,
    data: Vec<Tile>,
}

impl Grid {
    fn get(&self, sx: isize, sy: isize) -> Option<Tile> {
        let linear = self.linearize(sx, sy)?;
        Some(self.data[linear])
    }

    fn set(&mut self, sx: isize, sy: isize, value: Tile) -> Option<Tile> {
        let linear = self.linearize(sx, sy)?;
        let prev = self.data[linear];
        self.data[linear] = value;
        Some(prev)
    }

    fn linearize(&self, sx: isize, sy: isize) -> Option<usize> {
        if sx < 0 || sy < 0 {
            return None;
        }

        let x = sx.cast_unsigned();
        let y = sy.cast_unsigned();

        if x >= self.width || y >= self.height {
            return None;
        }

        Some(y * self.width + x)
    }
}

impl Display for Grid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for y in 0..self.height.cast_signed() {
            for x in 0..self.width.cast_signed() {
                write!(f, "{}", self.get(x, y).unwrap())?;
            }
            if y + 1 < self.height.cast_signed() {
                writeln!(f)?;
            }
        }
        Ok(())
    }
}

fn parse(input: &str) -> Result<Grid, Box<dyn Error>> {
    let mut lines = input.lines();

    let first = lines.next().ok_or("expected at least 1 line, got 0")?;
    let mut data = first
        .chars()
        .map(Tile::try_from)
        .collect::<Result<Vec<_>, _>>()?;

    let width = data.len();
    for line in lines {
        let tiles = line
            .chars()
            .map(Tile::try_from)
            .collect::<Result<Vec<_>, _>>()?;

        if width != tiles.len() {
            Err(format!(
                "expected line widths to match {width}, but got {}",
                tiles.len()
            ))?;
        }

        data.extend(tiles);
    }

    Ok(Grid {
        width,
        height: data.len() / width,
        data,
    })
}

fn deduce_traces(grid: &mut Grid) {
    for y in 0..grid.height.cast_signed() {
        for x in 0..grid.width.cast_signed() {
            if !matches!(grid.get(x, y), Some(Tile::Damaged)) {
                continue;
            }

            // treating non-existing coordinates as obstruction - they can't be connected to
            // Some(true|false) => hard requirement, None => no requirement
            let top = match grid.get(x, y - 1) {
                Some(Tile::Vertical | Tile::BottomRight | Tile::BottomLeft) => Some(true),
                Some(Tile::Damaged) => None,
                _ => Some(false),
            };

            let right = match grid.get(x + 1, y) {
                Some(Tile::Horizontal | Tile::TopLeft | Tile::BottomLeft) => Some(true),
                Some(Tile::Damaged) => None,
                _ => Some(false),
            };

            let bottom = match grid.get(x, y + 1) {
                Some(Tile::Vertical | Tile::TopRight | Tile::TopLeft) => Some(true),
                Some(Tile::Damaged) => None,
                _ => Some(false),
            };
            let left = match grid.get(x - 1, y) {
                Some(Tile::Horizontal | Tile::TopRight | Tile::BottomRight) => Some(true),
                Some(Tile::Damaged) => None,
                _ => Some(false),
            };

            let deduced_t = match (top, right, bottom, left) {
                (Some(true), Some(true), Some(false) | None, Some(false) | None)
                | (Some(true) | None, Some(true) | None, Some(false), Some(false)) => {
                    Tile::TopRight
                }
                (Some(true), Some(false) | None, Some(true), Some(false) | None)
                | (Some(true) | None, Some(false), Some(true) | None, Some(false)) => {
                    Tile::Vertical
                }
                (Some(true), Some(false) | None, Some(false) | None, Some(true))
                | (Some(true) | None, Some(false), Some(false), Some(true) | None) => Tile::TopLeft,
                (Some(false) | None, Some(true), Some(true), Some(false) | None)
                | (Some(false), Some(true) | None, Some(true) | None, Some(false)) => {
                    Tile::BottomRight
                }
                (Some(false) | None, Some(true), Some(false) | None, Some(true))
                | (Some(false), Some(true) | None, Some(false), Some(true) | None) => {
                    Tile::Horizontal
                }
                (Some(false) | None, Some(false) | None, Some(true), Some(true))
                | (Some(false), Some(false), Some(true) | None, Some(true) | None) => {
                    Tile::BottomLeft
                }
                _ => continue,
            };

            grid.set(x, y, deduced_t);
        }
    }
}

fn deduce_deterministically(board: &mut Grid) {
    let mut open = board
        .data
        .iter()
        .filter(|t| matches!(t, Tile::Damaged))
        .count();

    loop {
        deduce_traces(board);

        let new_open = board
            .data
            .iter()
            .filter(|t| matches!(t, Tile::Damaged))
            .count();

        if open == new_open {
            break;
        }
        open = new_open;
    }
}

fn print_us(grid: &Grid) -> usize {
    let mut print_us = 0usize;
    for y in 0..grid.height.cast_signed() {
        for x in 0..grid.width.cast_signed() {
            let base_us = match grid.get(x, y) {
                Some(Tile::Vertical) => 2,
                Some(Tile::Horizontal) => 3,
                Some(Tile::BottomRight) => 5,
                Some(Tile::BottomLeft) => 7,
                Some(Tile::TopRight) => 11,
                Some(Tile::TopLeft) => 13,
                _ => 0,
            };
            let pos_factor = 1 + y.cast_unsigned() + (1000 * x.cast_unsigned());

            print_us += base_us * pos_factor;
        }
    }

    print_us
}

fn part1(grid: &mut Grid) -> usize {
    deduce_deterministically(grid);
    print_us(grid)
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("inputs/day09.txt")?;
    let data = parse(&input)?;
    println!("part 1: {}", part1(&mut data.clone()));
    // println!("part 2: {}", part2(&data));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> Grid {
        let mut grid = Grid {
            width: 6,
            height: 6,
            data: vec![Tile::Damaged; 6 * 6],
        };

        grid.set(3, 0, Tile::Obstruction);
        grid.set(0, 2, Tile::BottomRight);
        grid.set(4, 2, Tile::BottomRight);
        grid.set(0, 3, Tile::TopRight);
        grid.set(3, 3, Tile::BottomLeft);
        grid.set(3, 5, Tile::Obstruction);

        grid
    }

    #[test]
    fn test_deduction_example() {
        let mut grid = example();

        deduce_deterministically(&mut grid);

        assert_eq!(grid.get(0, 0), Some(Tile::BottomRight));
        assert_eq!(grid.get(1, 0), Some(Tile::Horizontal));
        assert_eq!(grid.get(2, 0), Some(Tile::BottomLeft));
        assert_eq!(grid.get(3, 0), Some(Tile::Obstruction));
        assert_eq!(grid.get(4, 0), Some(Tile::BottomRight));
        assert_eq!(grid.get(5, 0), Some(Tile::BottomLeft));

        assert_eq!(grid.get(0, 1), Some(Tile::TopRight));

        assert_eq!(grid.get(0, 2), Some(Tile::BottomRight));
        assert_eq!(grid.get(3, 2), Some(Tile::TopLeft));
        assert_eq!(grid.get(4, 2), Some(Tile::BottomRight));

        assert_eq!(grid.get(0, 3), Some(Tile::TopRight));
        assert_eq!(grid.get(3, 3), Some(Tile::BottomLeft));

        assert_eq!(grid.get(0, 4), Some(Tile::BottomRight));

        assert_eq!(grid.get(0, 5), Some(Tile::TopRight));
        assert_eq!(grid.get(1, 5), Some(Tile::Horizontal));
        assert_eq!(grid.get(2, 5), Some(Tile::TopLeft));
        assert_eq!(grid.get(3, 5), Some(Tile::Obstruction));
        assert_eq!(grid.get(4, 5), Some(Tile::TopRight));
        assert_eq!(grid.get(5, 5), Some(Tile::TopLeft));
    }

    #[test]
    fn test_part1_example1() {
        let example = "F-7\n|#|\nL-J\n";
        let mut grid = parse(example).unwrap();
        let result = part1(&mut grid);

        assert_eq!(result, 50_104);
    }

    #[test]
    fn test_part1_example2() {
        let example = "..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n.....-...|\n..7#L..|..\n|.........\n..||..-.-.\n..........\n";
        let mut grid = parse(example).unwrap();
        let result = part1(&mut grid);

        assert_eq!(result, 1_853_455);
    }
}
