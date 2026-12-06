use std::{
    collections::{HashMap, HashSet},
    error::Error,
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

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("inputs/day06.txt")?;
    let data = parse(&input)?;
    println!("part 1: {}", part1(&data));
    // println!("part 2: {}", part2(&data));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_example() {
        let example = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n";
        let input = parse(example).unwrap();
        assert_eq!(part1(&input), 6);
    }
}
