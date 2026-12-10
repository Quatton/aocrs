use std::{
    collections::{HashMap, HashSet, VecDeque},
    str::FromStr,
};

use crate::Expression::SameDistanceFrom;

#[derive(Debug, Clone, Hash, Eq, PartialEq)]
enum Expression {
    At([i32; 2]),
    From([i32; 2], String),
    Between(String, String),
    SameDistanceFrom(String, String),
}

impl FromStr for Expression {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // do some heuristic greedy parsing.

        if s.contains("at") {
            let coords = s.split("at").nth(1).unwrap();
            let coords: Vec<i32> = coords
                .split(',')
                .map(|x| x.trim().parse().unwrap())
                .collect();
            return Ok(Expression::At([coords[0], coords[1]]));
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

            return Ok(Expression::From(
                [coords[0], coords[1]],
                parts[1].trim().to_string(),
            ));
        }

        if s.contains("between") {
            let parts: Vec<&str> = s.trim_prefix("between").split("and").collect();

            return Ok(Expression::Between(
                parts[0].trim().to_string(),
                parts[1].trim().to_string(),
            ));
        }
        Err(())
    }
}

struct AliasStore {
    id: HashMap<String, String>,
    sets: HashMap<String, HashSet<String>>,
}

impl AliasStore {
    fn new() -> Self {
        Self {
            id: HashMap::new(),
            sets: HashMap::new(),
        }
    }

    fn add(&mut self, a: String, b: String) -> bool {
        // case 1: both don't exist in the store
        if !self.id.contains_key(&a) && !self.id.contains_key(&b) {
            // make "b" the alias of "a"
            let id = a.clone();
            self.id.insert(a.clone(), id.clone());
            self.id.insert(b.clone(), id.clone());
            self.sets.insert(id, HashSet::from([a.clone(), b.clone()]));

        // case 2: one exists, add the other
        } else if self.id.contains_key(&a) && !self.id.contains_key(&b) {
            let id = self.id[&a].clone();
            let set = self.sets.get_mut(&id).unwrap();

            self.id.insert(b.clone(), id);
            set.insert(b.clone());
        } else if self.id.contains_key(&b) && !self.id.contains_key(&a) {
            let id = self.id.get(&b).unwrap().clone();
            let set = self.sets.get_mut(&id).unwrap();
            self.id.insert(a.clone(), id);
            set.insert(a.clone());
        } else {
            // both exist, merge
            let i = self.id.get(&a).unwrap().clone();
            let j = self.id.get(&b).unwrap().clone();

            if i == j {
                return false;
            }

            let set_a = self.sets.remove(&i).unwrap();
            let set_b = self.sets.get_mut(&j).unwrap();

            for x in &set_a {
                self.id.insert(x.clone(), j.clone());
            }

            set_b.extend(set_a);
        }

        true
    }

    fn is_alias(&self, a: &str, b: &str) -> bool {
        a == b
            || matches!(
                (self.id.get(a), self.id.get(b)),
                (Some(a_id), Some(b_id)) if a_id == b_id
            )
    }

    fn alias_or_self<'a>(&'a self, a: &'a str) -> &'a str {
        self.id.get(a).map(|s| s.as_str()).unwrap_or(a)
    }
}

fn parse_declaration(input: &str) -> (String, Expression) {
    let (name, expr) = input.split_once(" is ").unwrap();

    (name.to_string(), expr.parse().unwrap())
}

struct Environment {
    decls: HashMap<String, Expression>,
    alias_store: AliasStore,
    cached_res: HashMap<String, [i32; 2]>,
}

impl Environment {
    fn new() -> Self {
        Self {
            decls: HashMap::new(),
            alias_store: AliasStore::new(),
            cached_res: HashMap::new(),
        }
    }

    fn evaluate(&mut self, name: &str) -> Option<[i32; 2]> {
        self.evaluate_inner(name, &mut HashSet::new())
    }

    fn evaluate_inner(&mut self, name: &str, evaluating: &mut HashSet<String>) -> Option<[i32; 2]> {
        let alias = self.alias_store.alias_or_self(name).to_owned();

        if let Some(coords) = self.cached_res.get(&alias) {
            return Some(*coords);
        }
        if !evaluating.insert(alias.clone()) {
            return None;
        }

        let Some(expression) = self.decls.get(&alias).cloned() else {
            evaluating.remove(&alias);
            return None;
        };

        let coords = match expression {
            Expression::At(coords) => Some(coords),
            Expression::From(offset, dependency) => self
                .evaluate_inner(&dependency, evaluating)
                .map(|coords| [coords[0] + offset[0], coords[1] + offset[1]]),

            Expression::Between(a, b) => {
                match (
                    self.evaluate_inner(&a, evaluating),
                    self.evaluate_inner(&b, evaluating),
                ) {
                    (Some(a), Some(b)) => Some([(a[0] + b[0]) / 2, (a[1] + b[1]) / 2]),
                    _ => None,
                }
            }
            Expression::SameDistanceFrom(a, b) => {
                match (
                    self.evaluate_inner(&a, evaluating),
                    self.evaluate_inner(&b, evaluating),
                ) {
                    (Some(a), Some(b)) => Some([2 * b[0] - a[0], 2 * b[1] - a[1]]),
                    _ => None,
                }
            }
        };

        if let Some(coords) = coords {
            self.cached_res.insert(alias.clone(), coords);
            evaluating.remove(&alias);
            return Some(coords);
        }

        evaluating.remove(&alias);
        None
    }

    fn import_decls(&mut self, decls: Vec<(String, Expression)>) {
        let alias_store = &mut self.alias_store;
        let mut decl_map_mul = HashMap::new();

        for (name, expr) in decls {
            decl_map_mul
                .entry(name.clone())
                .and_modify(|v: &mut HashSet<Expression>| {
                    v.insert(expr.clone());
                })
                .or_insert(HashSet::from([expr.clone()]));
        }

        loop {
            let mut has_changed = false;

            for (k, vs) in decl_map_mul.iter() {
                let checkable = vs
                    .iter()
                    .filter(|v| matches!(v, Expression::Between(_, _) | Expression::From(_, _)))
                    .collect::<Vec<_>>();

                for expa in 0..checkable.len() {
                    for expb in 1..checkable.len() {
                        let expa = checkable[expa];
                        let expb = checkable[expb];

                        if let (Expression::Between(a1, b1), Expression::Between(a2, b2)) =
                            (expa, expb)
                        {
                            if alias_store.is_alias(a1, a2) {
                                has_changed |= alias_store.add(b1.clone(), b2.clone());
                            }
                            if alias_store.is_alias(a1, b2) {
                                has_changed |= alias_store.add(b1.clone(), a2.clone());
                            }
                            if alias_store.is_alias(b1, a2) {
                                has_changed |= alias_store.add(a1.clone(), b2.clone());
                            }
                            if alias_store.is_alias(b1, b2) {
                                has_changed |= alias_store.add(a1.clone(), a2.clone());
                            }
                        }

                        if let (Expression::From(o1, d1), Expression::From(o2, d2)) = (expa, expb)
                            && o1 == o2
                        {
                            has_changed |= alias_store.add(d1.clone(), d2.clone());
                        }
                    }
                }

                for exp in checkable {
                    if let Expression::Between(a, b) = exp
                        && alias_store.is_alias(a, b)
                    {
                        has_changed |= alias_store.add(k.clone(), a.clone());
                    }
                }
            }

            let decl_between_and_froms = decl_map_mul.clone().into_iter().collect::<Vec<_>>();

            // cross check between decl_map_mul
            for decla in 0..decl_between_and_froms.len() {
                for declb in decla + 1..decl_between_and_froms.len() {
                    let (namea, expra) = &decl_between_and_froms[decla];
                    let (nameb, exprb) = &decl_between_and_froms[declb];

                    // check if at least one expra matches exprb

                    let mut found = false;
                    for ea in expra
                        .iter()
                        .filter(|e| matches!(e, Expression::Between(_, _) | Expression::From(_, _)))
                    {
                        if found {
                            break;
                        }
                        for eb in exprb.iter().filter(|e| {
                            matches!(e, Expression::Between(_, _) | Expression::From(_, _))
                        }) {
                            if found {
                                break;
                            }
                            match (ea, eb) {
                                (Expression::Between(a1, b1), Expression::Between(a2, b2)) => {
                                    if alias_store.is_alias(a1, a2) && alias_store.is_alias(b1, b2)
                                        || alias_store.is_alias(a1, b2)
                                            && alias_store.is_alias(b1, a2)
                                    {
                                        found = true;
                                    }
                                }
                                (Expression::From(o1, d1), Expression::From(o2, d2))
                                    if o1 == o2 && alias_store.is_alias(d1, d2) =>
                                {
                                    found = true;
                                }
                                _ => {}
                            }
                        }
                    }

                    if found {
                        alias_store.add(namea.clone(), nameb.clone());
                        has_changed = true;
                    }
                }
            }

            // merge items with the same alias
            for (id, entries) in &alias_store.sets {
                let merged = entries
                    .iter()
                    .filter_map(|e| decl_map_mul.remove(e))
                    .flatten()
                    .collect::<HashSet<_>>();

                decl_map_mul
                    .entry(id.to_string())
                    .and_modify(|v| v.extend(merged.clone()))
                    .or_insert(merged);
            }

            // replace aliases in decl_map_mul
            for vs in decl_map_mul.values_mut() {
                *vs = vs
                    .iter()
                    .map(|v| match v {
                        Expression::At(coords) => Expression::At(*coords),
                        Expression::Between(a, b) => {
                            let a = alias_store.alias_or_self(a).to_owned();
                            let b = alias_store.alias_or_self(b).to_owned();
                            Expression::Between(a, b)
                        }
                        Expression::From(offset, dep) => {
                            let dep = alias_store.alias_or_self(dep).to_owned();
                            Expression::From(*offset, dep)
                        }
                        Expression::SameDistanceFrom(a, b) => {
                            let a = alias_store.alias_or_self(a).to_owned();
                            let b = alias_store.alias_or_self(b).to_owned();
                            Expression::SameDistanceFrom(a, b)
                        }
                    })
                    .collect();
            }

            if !has_changed {
                break;
            }
        }

        let decl_map_mul_entries = decl_map_mul.clone().into_iter().collect::<Vec<_>>();

        for (name, expr) in decl_map_mul_entries.iter().take(decl_map_mul.len()) {
            for v in expr {
                match v {
                    Expression::Between(a, b) => {
                        for [ab, ba] in [[a, b], [b, a]] {
                            let expr = Expression::SameDistanceFrom(ba.clone(), name.clone());

                            decl_map_mul
                                .entry(ab.clone())
                                .and_modify(|v: &mut HashSet<Expression>| {
                                    v.insert(expr.clone());
                                })
                                .or_insert(HashSet::from([expr.clone()]));
                        }
                    }
                    Expression::From(coord, dep) => {
                        let expr = Expression::From([-coord[0], -coord[1]], name.clone());

                        decl_map_mul
                            .entry(dep.clone())
                            .and_modify(|v| {
                                v.insert(expr.clone());
                            })
                            .or_insert(HashSet::from([expr.clone()]));
                    }
                    _ => {}
                }
            }
        }

        let decl_map = &mut self.decls;

        let mut decl_map_vec = decl_map_mul.clone().into_iter().collect::<VecDeque<_>>();

        loop {
            let mut has_changed = false;
            let pending = decl_map_vec.len();

            for _ in 0..pending {
                let (k, vs) = decl_map_vec.pop_front().unwrap();

                for v in vs.iter() {
                    let defined = match v {
                        Expression::At(_) => true,
                        Expression::Between(a, b) => {
                            decl_map.contains_key(a) && decl_map.contains_key(b)
                        }
                        Expression::From(_, dep) => decl_map.contains_key(dep),
                        SameDistanceFrom(a, b) => {
                            decl_map.contains_key(a) && decl_map.contains_key(b)
                        }
                    };
                    if defined {
                        has_changed = true;
                        decl_map.insert(k.clone(), v.clone());
                        break;
                    }
                }

                if !decl_map.contains_key(&k) {
                    decl_map_vec.push_back((k, vs));
                }
            }

            if !has_changed {
                break;
            }
        }

        println!("{:?}", decl_map_vec);
    }
}

fn main() {
    let input = aoc::read_input_arg(2026, 7).expect("could not read input");

    let decls: Vec<_> = input.lines().map(parse_declaration).collect();

    let mut env = Environment::new();
    env.import_decls(decls);

    let shovel_val = env.evaluate("SHOVEL").unwrap();
    println!("Part 1: {},{}", shovel_val[0], shovel_val[1]);

    let x_val = env.evaluate("X").unwrap();
    println!("Part 2: {},{}", x_val[0], x_val[1]);
}
