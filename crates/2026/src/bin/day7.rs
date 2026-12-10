use std::collections::HashMap;

#[derive(Debug, Clone, Hash, Eq, PartialEq)]
enum Expression<'a> {
    At([i32; 2]),
    From([i32; 2], &'a str),
    Between(&'a str, &'a str),
}

impl<'a> Expression<'a> {
    fn from_string(s: &'a str) -> Self {
        // do some heuristic greedy parsing.

        if s.contains("at") {
            let coords = s.split("at").nth(1).unwrap();
            let coords: Vec<i32> = coords
                .split(',')
                .map(|x| x.trim().parse().unwrap())
                .collect();
            return Expression::At([coords[0], coords[1]]);
        }

        if s.contains("from") {
            let parts: Vec<&str> = s.split("from").collect();
            let coords: Vec<i32> = parts[0]
                .split(',')
                .map(|x| {
                    x.trim()
                        .replace("+", "")
                        .parse()
                        .unwrap_or_else(|_| panic!("parse failed for {}", x))
                })
                .collect();

            return Expression::From([coords[0], coords[1]], parts[1].trim());
        }

        if s.contains("between") {
            let parts: Vec<&str> = s.trim_prefix("between").split("and").collect();

            return Expression::Between(parts[0].trim(), parts[1].trim());
        }

        panic!("cannot parse {}", s);
    }
}

fn parse_declaration(input: &str) -> (&str, Expression<'_>) {
    let (name, expr) = input.split_once(" is ").unwrap();

    (name, Expression::from_string(expr))
}

fn create_matrix<'a>(
    decls: &'a Vec<(&'a str, Expression<'a>)>,
) -> Vec<(HashMap<&'a str, i32>, [i32; 2])> {
    let mut mat = Vec::new();
    for (name, expr) in decls {
        let mut coeff = HashMap::new();

        match expr {
            Expression::At(rhs) => {
                coeff.insert(*name, 1);
                mat.push((coeff, *rhs));
            }
            Expression::From(v, s) => {
                coeff.insert(*s, -1);
                coeff.insert(*name, 1);
                mat.push((coeff, *v));
            }
            Expression::Between(s1, s2) => {
                coeff.insert(*s1, -1);
                coeff.insert(*s2, -1);
                coeff.insert(*name, 2);
                mat.push((coeff, [0, 0]));
            }
        }
    }

    mat
}

fn gcd(mut a: i32, mut b: i32) -> i32 {
    a = a.abs();
    b = b.abs();
    while b != 0 {
        let t = b;
        b = a % b;
        a = t;
    }
    a
}

fn solve(mut mat: Vec<(HashMap<&str, i32>, [i32; 2])>) -> HashMap<&str, [i32; 2]> {
    let mut solved = HashMap::new();

    loop {
        let mut to_remove = Vec::new();

        for (coeffs, rhs) in &mat {
            if coeffs.len() == 1 {
                let (name, coeff) = coeffs.iter().next().unwrap();
                let sol = [rhs[0] / *coeff, rhs[1] / *coeff];

                to_remove.push((*name, sol));
            }
        }

        if to_remove.is_empty() {
            break;
        }

        for (name, [x, y]) in to_remove {
            solved.insert(name, [x, y]);

            for (coeff2, rhs2) in &mut mat {
                if let Some(val) = coeff2.remove(&name) {
                    rhs2[0] -= val * x;
                    rhs2[1] -= val * y;
                }
            }
        }
    }

    // remove solved rows from mat
    mat.retain(|(c, _)| !c.is_empty());

    let mut pivots = Vec::new();

    while !mat.is_empty() {
        let best_idx = mat
            .iter()
            .enumerate()
            .min_by_key(|(_, (c, _))| {
                let min_c = c.values().map(|v| v.abs()).min().unwrap_or(i32::MAX);
                (c.len(), min_c)
            })
            .unwrap()
            .0;

        let (p_coeffs, p_rhs) = mat.swap_remove(best_idx);
        let (&pivot_name, &p_coeff) = p_coeffs.iter().min_by_key(|(_, v)| v.abs()).unwrap();

        for (u_coeffs, u_rhs) in &mut mat {
            if let Some(&mult) = u_coeffs.get(pivot_name) {
                let g = gcd(p_coeff, mult);
                let scale_u = p_coeff / g;
                let scale_p = mult / g;
                let mut new_coeffs = HashMap::new();

                for &col in p_coeffs.keys().chain(u_coeffs.keys()) {
                    if col == pivot_name {
                        continue;
                    }

                    let v = scale_u * u_coeffs.get(col).unwrap_or(&0)
                        - scale_p * p_coeffs.get(col).unwrap_or(&0);

                    if v != 0 {
                        new_coeffs.insert(col, v);
                    }
                }

                let mut nx = u_rhs[0] * scale_u - p_rhs[0] * scale_p;
                let mut ny = u_rhs[1] * scale_u - p_rhs[1] * scale_p;

                let row_g = new_coeffs.values().fold(gcd(nx, ny), |acc, &v| gcd(acc, v));

                if row_g > 1 {
                    for v in new_coeffs.values_mut() {
                        *v /= row_g;
                    }
                    nx /= row_g;
                    ny /= row_g;
                }

                *u_coeffs = new_coeffs;
                u_rhs[0] = nx;
                u_rhs[1] = ny;
            }
        }

        pivots.push((pivot_name, p_coeffs, p_rhs));
        mat.retain(|(c, _)| !c.is_empty());
    }

    for (pivot_name, coeffs, p_rhs) in pivots.into_iter().rev() {
        let p_coeff = coeffs[&pivot_name];
        let mut rem_x = p_rhs[0];
        let mut rem_y = p_rhs[1];

        for (col, &val) in &coeffs {
            if *col == pivot_name {
                continue;
            }
            // If `col` was never solved or pivoted, it's a free variable -> default to [0, 0]
            let [vx, vy] = *solved.entry(*col).or_insert([0, 0]);
            rem_x -= val * vx;
            rem_y -= val * vy;
        }

        solved.insert(pivot_name, [rem_x / p_coeff, rem_y / p_coeff]);
    }

    solved
}

fn main() {
    let input = aoc::read_input_arg(2026, 7).expect("could not read input");

    let decls: Vec<_> = input.lines().map(parse_declaration).collect();

    let mat = create_matrix(&decls);

    let solved = solve(mat);

    let shovel = solved.get("SHOVEL").unwrap();
    let x = solved.get("X").unwrap();

    println!("Part 1: {},{}", shovel[0], shovel[1]);
    println!("Part 2: {},{}", x[0], x[1]);
}
