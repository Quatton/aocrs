use std::ops::ControlFlow;

fn solve(line: &str) -> usize {
    let chars: Vec<char> = line.chars().collect();

    for len in 1..line.len() {
        if is_chunk_possible(&chars, len) {
            return len;
        }
    }

    line.len()
}

fn is_chunk_possible(chars: &[char], len: usize) -> bool {
    let mut chunks = chars.chunks(len);
    let first_chunk = chunks.next().expect("Chunk has size of 0");

    chunks
        .try_fold(first_chunk.to_vec(), |acc, cur| match and(&acc, cur) {
            Some(product) => ControlFlow::Continue(product),
            None => ControlFlow::Break(acc),
        })
        .is_continue()
}

fn and(s1: &[char], s2: &[char]) -> Option<Vec<char>> {
    let mut res = vec![];

    for (&c1, &c2) in s1.iter().zip(s2.iter()) {
        if c1 == c2 || c2 == '?' {
            res.push(c1);
        } else if c1 == '?' {
            res.push(c2);
        } else {
            return None;
        }
    }

    Some(res)
}

fn main() {
    let input = aoc::read_input_arg(2026, 4).expect("could not read input");

    let lines = input.lines().collect::<Vec<_>>();

    let part1: usize = lines.iter().map(|&l| solve(l)).sum();

    let part2 = solve(&input.replace('\n', ""));

    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}
