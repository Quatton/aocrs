use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

fn main() {
    let input = aoc::read_input_arg(2026, 1).expect("could not read input");

    let lines: Vec<u64> = input.lines().map(|l| l.parse::<u64>().unwrap()).collect();

    let mut occurence: HashMap<u64, u64> = HashMap::new();

    for num in lines {
        occurence
            .entry(num)
            .and_modify(|t| {
                *t += 1;
            })
            .or_insert(1);
    }

    let mut minh: BinaryHeap<(Reverse<u64>, u64)> = BinaryHeap::new();
    let mut maxh: BinaryHeap<(u64, u64)> = BinaryHeap::new();

    let limit = 3;

    for (num, t) in occurence {
        if minh.len() < limit {
            minh.push((Reverse(t), num));
        } else if let Some(&(Reverse(peek_min), _)) = minh.peek()
            && t > peek_min
        {
            minh.pop();
            minh.push((Reverse(t), num));
        }

        if maxh.len() < limit {
            maxh.push((t, num));
        } else if let Some(&(peek_max, _)) = maxh.peek()
            && t < peek_max
        {
            maxh.pop();
            maxh.push((t, num));
        }
    }

    let mut prod = 1;

    for (_, num) in minh {
        prod *= num;
    }

    let mut prod2 = 1;
    for (_, num) in maxh {
        prod2 *= num;
    }

    println!("Part 1: {prod}");
    println!("Part 2: {prod2}");
}
