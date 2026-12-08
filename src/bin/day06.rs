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
            .filter(|(_, n)| n.len() != 4)
            .map(|(&id, _)| id)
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

    fn distance(self, other: RotCoord) -> i64 {
        let du = (self.u - other.u).abs();
        let dv = (self.v - other.v).abs();
        du.max(dv)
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
    .iter()
    .map(Coord::to_string)
    .collect::<Vec<_>>()
    .join("; ")
}

fn trilaterate<const N: usize>(input: &Graph, bases: [(u32, Coord); N], target: u32) -> Vec<Coord> {
    const { assert!(N > 0, "need at least one base") };

    let distances = manhattan_distances(input, target, bases.map(|(id, _)| id));

    // rotate coordinate system so we can use the identity |a| + |b| = max(|a+b|, |a-b|)
    let rotated = bases.map(|(_, point)| point.rotate());

    // create box bounds where points u,v with low_u <= u <= high_u and low_v <= v <= high_v are _no farther_ than d_i (i < N)
    // unwraping because min/max can't fail since the iterators are never empty
    let low_u = (0..N).map(|i| rotated[i].u - distances[i]).max().unwrap();
    let high_u = (0..N).map(|i| rotated[i].u + distances[i]).min().unwrap();
    let low_v = (0..N).map(|i| rotated[i].v - distances[i]).max().unwrap();
    let high_v = (0..N).map(|i| rotated[i].v + distances[i]).min().unwrap();

    // walk the box perimeter by fixing one coordinate (low & high each)
    let horizontal =
        (low_u..=high_u).flat_map(|u| [RotCoord { u, v: low_v }, RotCoord { u, v: high_v }]);
    let vertical =
        (low_v..=high_v).flat_map(|v| [RotCoord { u: low_u, v }, RotCoord { u: high_u, v }]);

    let candidates = horizontal.chain(vertical).collect::<HashSet<_>>();
    let mut found = vec![];

    for c in candidates {
        if (c.u + c.v).rem_euclid(2) != 0 {
            // would not be a integer point when rotated back
            continue;
        }

        // check distances to all base points match utilizing the rotated identity
        if (0..N).all(|i| c.distance(rotated[i]) == distances[i]) {
            found.push(c.rotate_back());
        }
    }

    found
}

fn manhattan_distances<const N: usize>(graph: &Graph, from: u32, goals: [u32; N]) -> [i64; N] {
    let mut found = [None; N];
    let mut remaining = N;

    let mut distances = HashMap::<u32, i64>::from([(from, 0)]);
    let mut discovered = VecDeque::from([from]);

    while let Some(node) = discovered.pop_front() {
        let d = distances[&node];

        for i in 0..N {
            if found[i].is_none() && node == goals[i] {
                found[i] = Some(d);
                remaining -= 1;
            }
        }
        if remaining == 0 {
            break;
        }

        for &n in &graph[&node] {
            if let Entry::Vacant(e) = distances.entry(n) {
                e.insert(d + 1);
                discovered.push_back(n);
            }
        }
    }

    found.map(Option::unwrap)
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
            vec![Coord { x: 12, y: 22 }]
        );
    }
}
