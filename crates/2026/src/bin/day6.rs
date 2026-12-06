use std::{
    collections::{HashMap, HashSet},
    hash::Hash,
};

fn main() {
    let input = aoc::read_input_arg(2026, 6).expect("could not read input");

    let connections: HashMap<u32, HashSet<u32>> = input
        .lines()
        .map(|line| {
            let (num, edges) = line.split_once('-').unwrap();
            let num = num.parse::<u32>().unwrap();
            let edges = edges.split(',').map(|e| e.parse::<u32>().unwrap());

            (num, edges.collect())
        })
        .collect();

    // dbg!(connections);

    let mut full_graph = connections.clone();

    for (node, edges) in connections {
        for e in edges {
            full_graph
                .entry(e)
                .and_modify(|ees| {
                    ees.insert(node);
                })
                .or_insert_with(|| HashSet::from([node]));
        }
    }

    let corners: HashSet<u32> = full_graph
        .iter()
        .filter(|(_, edges)| edges.len() == 2)
        .collect::<HashMap<_, _>>()
        .keys()
        .cloned()
        .cloned()
        .collect();

    let edges: HashSet<u32> = full_graph
        .iter()
        .filter(|(_, edges)| edges.len() == 3)
        .collect::<HashMap<_, _>>()
        .keys()
        .cloned()
        .cloned()
        .collect();

    let mut working_set: HashSet<u32> = full_graph.clone().keys().cloned().collect();

    working_set.retain(|k| !corners.contains(k) && !edges.contains(k));

    let mut trash_can: HashSet<u32> = corners.union(&edges).cloned().collect();

    let mut frontier = edges.clone();

    let mut potential_map: HashMap<u32, u32> = HashMap::new();

    for t in &trash_can {
        potential_map.insert(*t, 0);
    }

    let mut potential = 1;

    while working_set.len() > 1 {
        let mut next_frontier = HashSet::new();
        for f in &frontier {
            if let Some(connections) = full_graph.get(f) {
                for item in connections {
                    if !trash_can.contains(item) {
                        next_frontier.insert(*item);
                    }
                }
            }
            trash_can.insert(*f);
        }
        working_set.retain(|k| !next_frontier.contains(k));
        for n in &next_frontier {
            potential_map.insert(*n, potential);
        }
        potential += 1;
        frontier = next_frontier;
    }

    let center = *working_set.iter().next().unwrap();
    // dbg!(working_set);
    println!("Part 1: {center}");
}
