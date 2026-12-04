use std::collections::HashMap;

fn num(ch: &char) -> usize {
    match ch {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!(),
    }
}

fn dist(a: &char, b: &char) -> usize {
    let nb = num(b);
    let na = num(a);

    if nb <= na { nb + 6 - na } else { nb - na }
}

const STRIP: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
const MAX_DISTANCE: [char; 6] = ['r', 'v', 'b', 'g', 'y', 'o'];

fn through(line: &str) -> usize {
    let mut total = 0;

    for ch in line.chars() {
        let next = dist(&STRIP[total % 6], &ch);
        total += next;
    }

    total
}

fn main() {
    let input = aoc::read_input_arg(2026, 2).expect("could not read input");

    let lines: Vec<&str> = input.lines().collect();

    for line in lines {
        println!("Part 1: {}", through(line));

        let occurences = line.chars().fold(HashMap::new(), |mut m, c| {
            *m.entry(c).or_insert(0) += 1;
            m
        });

        let reconstruct = MAX_DISTANCE
            .map(|c| c.to_string().repeat(*occurences.get(&c).unwrap_or(&0)))
            .join("");

        println!("Part 2: {}", through(&reconstruct));
    }
}
