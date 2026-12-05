use std::{collections::HashSet, ops::Div, str::FromStr};

type ButtonNum = u32;

#[derive(Debug)]
enum Button {
    Append(ButtonNum),
    Mult(ButtonNum),
    Div(ButtonNum),
    Substitute(String, String),
    Oct,
    Bksp,
}

impl Button {
    fn operate(&self, num: ButtonNum) -> ButtonNum {
        let btn = self.operate_uncapped(num);
        if btn >= 10000 { num } else { btn }
    }

    fn operate_uncapped(&self, num: ButtonNum) -> ButtonNum {
        match self {
            Button::Append(bn) => num * 10 + *bn,
            Button::Mult(bn) => num * *bn,
            Button::Div(bn) => num.div(bn),
            Button::Bksp => num.div(10),
            Button::Oct => format!("{num:o}").parse::<ButtonNum>().unwrap(),
            Button::Substitute(a, b) => num.to_string().replace(a, b).parse().unwrap(),
        }
    }
}

fn num_at(s: &str, i: usize) -> ButtonNum {
    s.chars().nth(i).unwrap().to_digit(10).unwrap()
}

impl FromStr for Button {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "[bksp]" => return Ok(Button::Bksp),
            "[oct]" => return Ok(Button::Oct),
            _ => {}
        }

        match s.len() {
            3 => Ok(Button::Append(num_at(s, 1))),
            4 => match s.chars().nth(1).unwrap() {
                '*' => Ok(Button::Mult(num_at(s, 2))),
                '/' => Ok(Button::Div(num_at(s, 2))),
                _ => Err(()),
            },
            6 => Ok(Button::Substitute(
                s.chars().nth(1).unwrap().to_string(),
                s.chars().nth(4).unwrap().to_string(),
            )),
            _ => Err(()),
        }
    }
}

fn expand(buttons: &[Button]) -> ButtonNum {
    let mut last_iter = HashSet::from([0]);
    let mut concat = HashSet::from([0]);

    for _ in 0..3 {
        let mut next_iter = HashSet::new();
        for num in last_iter {
            for btn in buttons {
                next_iter.insert(btn.operate(num));
            }
        }
        let exclusive: HashSet<_> = next_iter.difference(&concat).copied().collect();
        concat.extend(&exclusive);
        // dbg!(&exclusive);
        last_iter = exclusive;
    }

    concat.iter().sum()
}

fn expand_infinite(buttons: &[Button]) -> ButtonNum {
    let mut last_iter = HashSet::from([0]);
    let mut concat = HashSet::from([0]);

    while !last_iter.is_empty() {
        let mut next_iter = HashSet::new();
        for num in last_iter {
            for btn in buttons {
                next_iter.insert(btn.operate(num));
            }
        }
        let exclusive: HashSet<_> = next_iter.difference(&concat).copied().collect();
        concat.extend(&exclusive);
        // dbg!(&exclusive);
        last_iter = exclusive;
    }

    concat.iter().sum()
}

fn expand_bounded(buttons: &[Button], max: ButtonNum, bound: ButtonNum) -> Vec<ButtonNum> {
    let mut last_iter = HashSet::from([0]);
    let mut concat = HashSet::from([0]);

    while !last_iter.is_empty() {
        let mut next_iter = HashSet::new();
        for num in last_iter {
            for btn in buttons {
                let operated = btn.operate_uncapped(num);
                if operated < bound {
                    next_iter.insert(operated);
                }
            }
        }
        let exclusive: HashSet<_> = next_iter.difference(&concat).copied().collect();
        concat.extend(&exclusive);
        last_iter = exclusive;
    }

    let mut fin = concat
        .into_iter()
        .map(|mut x| {
            while x > max {
                x /= 10
            }
            x
        })
        .collect::<HashSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();

    fin.sort_unstable();

    fin
}

fn main() {
    let input = aoc::read_input_arg(2026, 5).expect("could not read input");

    let buttons = input
        .split_whitespace()
        .flat_map(Button::from_str)
        .collect::<Vec<_>>();

    let part1 = expand(&buttons);
    let part2 = expand_infinite(&buttons);

    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}
