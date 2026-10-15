use std::{
    collections::HashMap,
    fmt::{Display, Write},
    str::FromStr,
};

#[repr(u8)]
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Spring {
    Operational,
    Damaged,
    Unknown,
}

impl Display for Spring {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let repr = match self {
            Spring::Damaged => '#',
            Spring::Operational => '.',
            Spring::Unknown => '?',
        };
        f.write_char(repr)
    }
}

impl Spring {
    fn from_char(c: char) -> Self {
        match c {
            '#' => Spring::Damaged,
            '.' => Spring::Operational,
            '?' => Spring::Unknown,
            _ => unreachable!(),
        }
    }
}

fn print_springs(springs: &[Spring]) {
    for spring in springs {
        print!("{spring}");
    }
    println!();
}

fn sprintf_springs(springs: &[Spring]) -> String {
    let mut s = String::new();
    for spring in springs {
        write!(s, "{spring}").unwrap();
    }
    s
}
struct Line {
    springs: Vec<Spring>,
    damaged: Vec<usize>,
}

impl FromStr for Line {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.split_once(' ')
            .map(|(pipes, damaged)| Line {
                springs: pipes.chars().map(Spring::from_char).collect(),
                damaged: damaged.split(',').map(|d| d.parse().unwrap()).collect(),
            })
            .ok_or(())
    }
}

impl Line {
    fn is_valid(&self, springs: &[Spring]) -> bool {
        let mut consecutive_damage = 0;
        let mut dmg_idx = 0;

        for spring in springs.iter().chain(std::iter::once(&Spring::Operational)) {
            match spring {
                Spring::Damaged => consecutive_damage += 1,
                Spring::Unknown => {
                    return true;
                }
                Spring::Operational => {
                    if consecutive_damage > 0 {
                        if dmg_idx >= self.damaged.len() {
                            return false;
                        }
                        let expected_damage = self.damaged[dmg_idx];
                        if consecutive_damage != expected_damage {
                            return false;
                        }
                        dmg_idx += 1;
                    }
                    consecutive_damage = 0;
                }
            }
        }

        if dmg_idx < self.damaged.len() {
            return false;
        }

        true
    }

    fn count_helper(&self, springs: Vec<Spring>) -> usize {
        let is_valid = self.is_valid(&springs);

        if !is_valid {
            return 0;
        }

        let next_unknown_idx = springs
            .iter()
            .enumerate()
            .find(|&(_, spring)| matches!(spring, Spring::Unknown));

        match next_unknown_idx {
            None => {
                // print_springs(&springs);
                1
            }
            Some((idx, _)) => {
                let mut first = springs.clone();
                let mut second = springs;
                first[idx] = Spring::Operational;
                second[idx] = Spring::Damaged;

                self.count_helper(first) + self.count_helper(second)
            }
        }
    }

    fn count(&self) -> usize {
        // println!("Counting for line: {:?}", sprintf_springs(&self.springs));
        self.count_helper(self.springs.clone())
    }

    fn count_group(&self) -> usize {
        // ..???....???.????##
        //       ^ at index X, we can split the line into two groups, and count each group separately, then multiply the counts together. problem is what should be Line.damaged for each group? is it always the same for each combination of ?. the answer is no, because e.g. damaged = [2, 2], it can be
        // ..##.............## or
        // .........##......##
        // both of which have different remaining damaged counts at the split point. so we need to branch into how many permutations for each damaged set

        self.count_group_helper(0, 0, 0)
            .map(|results| results.values().sum())
            .unwrap_or(0)
    }

    fn count_group_helper_as(
        &self,
        consecutive_damage: usize,
        as_spring: &Spring,
        current_idx: usize,
        current_damaged_idx: usize,
    ) -> Option<HashMap<(usize, usize, usize), usize>> {
        let current_damaged = self.damaged.get(current_damaged_idx).copied().unwrap_or(0);
        match as_spring {
            Spring::Damaged => {
                let next_consecutive_damage = consecutive_damage + 1;
                if next_consecutive_damage > current_damaged {
                    None
                } else {
                    self.count_group_helper(
                        next_consecutive_damage,
                        current_idx + 1,
                        current_damaged_idx,
                    )
                }
            }
            Spring::Operational => {
                if consecutive_damage > 0 {
                    if consecutive_damage != current_damaged {
                        None
                    } else {
                        self.count_group_helper(0, current_idx + 1, current_damaged_idx + 1)
                    }
                } else {
                    self.count_group_helper(0, current_idx + 1, current_damaged_idx)
                }
            }
            Spring::Unknown => {
                let mut results = HashMap::new();

                if let Some(op_results) = self.count_group_helper_as(
                    consecutive_damage,
                    &Spring::Operational,
                    current_idx,
                    current_damaged_idx,
                ) {
                    for (key, count) in op_results {
                        *results.entry(key).or_insert(0) += count;
                    }
                }

                if let Some(dmg_results) = self.count_group_helper_as(
                    consecutive_damage,
                    &Spring::Damaged,
                    current_idx,
                    current_damaged_idx,
                ) {
                    for (key, count) in dmg_results {
                        *results.entry(key).or_insert(0) += count;
                    }
                }

                if results.is_empty() {
                    None
                } else {
                    Some(results)
                }
            }
        }
    }

    fn count_group_helper(
        &self,
        consecutive_damage: usize,
        current_idx: usize,
        current_damaged_idx: usize,
    ) -> Option<HashMap<(usize, usize, usize), usize>> {
        if current_idx >= self.springs.len() {
            let mut next_damaged_idx = current_damaged_idx;
            if consecutive_damage > 0 {
                let current_damaged = self.damaged.get(current_damaged_idx).copied().unwrap_or(0);
                if consecutive_damage != current_damaged {
                    return None;
                }
                next_damaged_idx += 1;
            }
            if next_damaged_idx != self.damaged.len() {
                return None;
            }
            let mut results = HashMap::new();
            results.insert((consecutive_damage, current_idx, next_damaged_idx), 1);
            return Some(results);
        }

        let spring = &self.springs[current_idx];
        self.count_group_helper_as(consecutive_damage, spring, current_idx, current_damaged_idx)
    }
}

fn main() {
    let input = aoc::read_input_arg(2023, 12).expect("could not read input");

    let lines = input
        .lines()
        .map(|l| Line::from_str(l).unwrap())
        .collect::<Vec<_>>();

    let counts = lines.iter().map(|l| l.count()).collect::<Vec<_>>();
    let counts_group = lines.iter().map(|l| l.count_group()).collect::<Vec<_>>();

    // println!("{counts:?}");
    // println!("{counts_group:?}");

    println!("Part 1: {}", counts.iter().sum::<usize>());
    println!("Part 1 (alt): {}", counts_group.iter().sum::<usize>());

    let lines_two = lines
        .iter()
        .map(|l| Line {
            springs: [
                [l.springs.clone(), vec![Spring::Unknown]]
                    .concat()
                    .repeat(4),
                l.springs.clone(),
            ]
            .concat(),
            damaged: l.damaged.clone().repeat(5),
        })
        .collect::<Vec<_>>();

    let counts_two = lines_two
        .iter()
        .map(|l| l.count_group())
        .collect::<Vec<_>>();

    println!("{counts_two:?}");

    println!("Part 2: {}", counts_two.iter().sum::<usize>());
}
