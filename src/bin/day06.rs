use std::{
    collections::{HashMap, HashSet, VecDeque, hash_map::Entry},
    error::Error,
    fmt::Display,
    fs,
};

type Graph = HashMap<u32, HashSet<u32>>;

fn parse(input: &str) -> Result<Graph, Box<dyn Error>> {
    let mut graph = Graph::new();

    for line in input.lines() {
        let (n, list) = line.split_once('-').ok_or("Invalid spec")?;
        let node = str::parse::<u32>(n)?;

        for nn in list.split(',') {
            let neighbor = str::parse::<u32>(nn)?;
            graph.entry(node).or_default().insert(neighbor);
            graph.entry(neighbor).or_default().insert(node);
        }
    }

    Ok(graph)
}

fn remove_node(graph: &mut Graph, id: u32) {
    let neighbors = graph.remove(&id);

    for neighbor in neighbors.unwrap_or_default() {
        if let Some(neighbor_neighbors) = graph.get_mut(&neighbor) {
            neighbor_neighbors.remove(&id);
        }
    }
}

fn part1(input: &Graph) -> u32 {
    let mut graph = input.clone();

    while graph.len() > 1 {
        let to_remove = graph
            .iter()
            .filter(|node| node.1.len() != 4)
            .map(|node| *node.0)
            .collect::<Vec<_>>();

        for id in to_remove {
            remove_node(&mut graph, id);
        }
    }

    *graph.keys().next().unwrap()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Coord {
    x: i64,
    y: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct RotCoord {
    u: i64,
    v: i64,
}

impl Coord {
    fn rotate(self) -> RotCoord {
        RotCoord {
            u: self.x + self.y,
            v: self.x - self.y,
        }
    }
}

impl RotCoord {
    #[allow(clippy::manual_midpoint)]
    fn rotate_back(self) -> Coord {
        Coord {
            x: (self.u + self.v) / 2,
            y: (self.u - self.v) / 2,
        }
    }
}

impl Display for Coord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

fn part2(input: &Graph) -> String {
    trilaterate(
        input,
        [
            (1, Coord { x: 47, y: 30 }),
            (2, Coord { x: 29, y: 59 }),
            (3, Coord { x: 56, y: 35 }),
        ],
        2026,
    )
    .unwrap()
    .iter()
    .map(Coord::to_string)
    .fold(String::new(), |s, c| format!("{s}; {c}"))
}

fn trilaterate(input: &Graph, bases: [(u32, Coord); 3], target: u32) -> Option<Vec<Coord>> {
    let distances = manhattan_distances(input, target);

    // rotate coordinate system so we can use the identity |a| + |b| = max(|a+b|, |a-b|)
    let rotated = bases.map(|(_, point)| point.rotate());

    // create box bounds where points u,v with low_u <= u <= high_u and low_v <= v <= high_v are _no farther_ than d_i (i = [1,2,3])
    let low_u = (0..3).map(|i| rotated[i].u - distances[i]).max()?;
    let high_u = (0..3).map(|i| rotated[i].u + distances[i]).min()?;
    let low_v = (0..3).map(|i| rotated[i].v - distances[i]).max()?;
    let high_v = (0..3).map(|i| rotated[i].v + distances[i]).min()?;

    // walk the box perimeter by fixing one coordinate (low & high each)
    let horizontal =
        (low_u..=high_u).flat_map(|u| [RotCoord { u, v: low_v }, RotCoord { u, v: high_v }]);
    let vertical =
        (low_v..=high_v).flat_map(|v| [RotCoord { u: low_u, v }, RotCoord { u: high_u, v }]);

    let candidates = HashSet::<RotCoord>::from_iter(horizontal.chain(vertical));
    let mut found = vec![];

    for c in candidates {
        if (c.u + c.v).rem_euclid(2) != 0 {
            // would not be a integer point when rotated back
            continue;
        }

        let matches = // check distances to all base points match utilizing the rotated identity
            (0..3).all(|i| (c.u - rotated[i].u).abs().max((c.v - rotated[i].v).abs()) == distances[i]);

        if !matches {
            continue;
        }

        found.push(c.rotate_back());
    }

    Some(found)
}

fn manhattan_distances(graph: &Graph, from: u32) -> [i64; 3] {
    let mut goals = [None; 3];

    let mut distances = HashMap::<u32, i64>::from([(from, 0)]);
    let mut discovered = VecDeque::from([from]);

    while let Some(node) = discovered.pop_front() {
        if let Some(&d) = distances.get(&node) {
            if (1u32..=3u32).contains(&node) {
                goals[node as usize - 1] = Some(d);
            }

            if goals.iter().all(Option::is_some) {
                break;
            }

            for &n in graph.get(&node).unwrap() {
                if let Entry::Vacant(e) = distances.entry(n) {
                    e.insert(d + 1);
                    discovered.push_back(n);
                }
            }
        }
    }

    goals.map(Option::unwrap)
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("inputs/day06.txt")?;
    let data = parse(&input)?;
    println!("part 1: {}", part1(&data));
    println!("part 2: {}", part2(&data));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n";

    #[test]
    fn test_part1_example() {
        let input = parse(EXAMPLE).unwrap();
        assert_eq!(part1(&input), 6);
    }

    #[test]
    fn test_part2_example() {
        let input = parse(EXAMPLE).unwrap();
        assert_eq!(
            trilaterate(
                &input,
                [
                    (1, Coord { x: 11, y: 20 }),
                    (2, Coord { x: 10, y: 22 }),
                    (3, Coord { x: 12, y: 20 })
                ],
                7
            ),
            Some(vec![Coord { x: 12, y: 22 }])
        );
    }
}
