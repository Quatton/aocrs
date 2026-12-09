use std::collections::{HashMap, HashSet, VecDeque};

static REAL_COORD_1: [i32; 2] = [47, 30];
static REAL_COORD_2: [i32; 2] = [29, 59];
static REAL_COORD_3: [i32; 2] = [56, 35];

fn main() {
    let input = aoc::read_input_arg(2026, 6).expect("could not read input");

    let connections: HashMap<i32, HashSet<i32>> = input
        .lines()
        .map(|line| {
            let (num, edges) = line.split_once('-').unwrap();
            let num = num.parse::<i32>().unwrap();
            let edges = edges.split(',').map(|e| e.parse::<i32>().unwrap());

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

    let size = (full_graph.len()).isqrt();

    let corners: HashSet<i32> = full_graph
        .iter()
        .filter(|(_, edges)| edges.len() == 2)
        .collect::<HashMap<_, _>>()
        .keys()
        .cloned()
        .cloned()
        .collect();

    let edges: HashSet<i32> = full_graph
        .iter()
        .filter(|(_, edges)| edges.len() == 3)
        .collect::<HashMap<_, _>>()
        .keys()
        .cloned()
        .cloned()
        .collect();

    let mut working_set: HashSet<i32> = full_graph.clone().keys().cloned().collect();

    working_set.retain(|k| !corners.contains(k) && !edges.contains(k));

    let mut trash_can: HashSet<i32> = corners.union(&edges).cloned().collect();

    let mut frontier = edges.clone();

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
        frontier = next_frontier;
    }

    let center = *working_set.iter().next().unwrap();
    // dbg!(working_set);
    println!("Part 1: {center}");

    if full_graph.len() == 9 {
        return;
        // skip part 2 for the test input
    }

    let distance_map_from_all_corners = corners
        .iter()
        .map(|corner| {
            let mut distance_map: HashMap<i32, usize> = HashMap::from([(*corner, 0)]);
            let mut frontier = VecDeque::from([*corner]);

            while !frontier.is_empty() {
                let current = frontier.pop_front().unwrap();
                let current_distance = distance_map[&current];

                if let Some(connections) = full_graph.get(&current) {
                    for item in connections {
                        if !distance_map.contains_key(item) {
                            distance_map.insert(*item, current_distance + 1);
                            frontier.push_back(*item);
                        }
                    }
                }
            }
            distance_map
        })
        .collect::<Vec<_>>();

    let first_corner = *corners.iter().next().unwrap();
    let first_corner_distances = &distance_map_from_all_corners[0];

    // reorder the corners so that the
    // find the opposite corner
    let opposite_corner = *corners
        .iter()
        .find(|&&c| first_corner_distances[&c] == 2 * (size - 1))
        .unwrap();

    let remaining_corners = corners
        .iter()
        .filter(|&&c| c != first_corner && c != opposite_corner)
        .cloned()
        .collect::<Vec<_>>();

    let corners = [
        first_corner,
        remaining_corners[0],
        opposite_corner,
        remaining_corners[1],
    ];

    // easier to just rewrite than sort the distance maps
    let distance_map_from_all_corners = corners
        .iter()
        .map(|corner| {
            let mut distance_map: HashMap<i32, i32> = HashMap::from([(*corner, 0)]);
            let mut frontier = VecDeque::from([*corner]);

            while !frontier.is_empty() {
                let current = frontier.pop_front().unwrap();
                let current_distance = distance_map[&current];

                if let Some(connections) = full_graph.get(&current) {
                    for item in connections {
                        if !distance_map.contains_key(item) {
                            distance_map.insert(*item, current_distance + 1);
                            frontier.push_back(*item);
                        }
                    }
                }
            }
            distance_map
        })
        .collect::<Vec<_>>();

    let distance_matrix = ([1, 2, 3, 2026].iter())
        .map(|point| {
            distance_map_from_all_corners
                .iter()
                .map(|distance_map| distance_map[point])
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    // size - 1 + 2 * (y or x) = sum of adjacent corners
    // (y or x) = (sum of adjacent corners - size + 1) / 2

    let x_or_ys = distance_matrix
        .iter()
        .map(|row| (row[0] + row[1] - size as i32 + 1) / 2)
        .collect::<Vec<_>>();

    let y_or_xs = distance_matrix
        .iter()
        .map(|row| (row[0] + row[3] - size as i32 + 1) / 2)
        .collect::<Vec<_>>();

    let [xs, ys] = if REAL_COORD_2[0].abs_diff(REAL_COORD_1[0]) == x_or_ys[0].abs_diff(x_or_ys[1]) {
        // it's x
        [x_or_ys, y_or_xs]
    } else {
        // it's y
        [y_or_xs, x_or_ys]
    };

    let sgnx = (REAL_COORD_1[0] - REAL_COORD_2[0]) / (xs[0] - xs[1]);
    let sgny = (REAL_COORD_1[1] - REAL_COORD_2[1]) / (ys[0] - ys[1]);

    let real_coord_2026 = [
        REAL_COORD_1[0] + sgnx * (xs[3] - xs[0]),
        REAL_COORD_1[1] + sgny * (ys[3] - ys[0]),
    ];

    println!("Part 2: {:?}", real_coord_2026);
}
