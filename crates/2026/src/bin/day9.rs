use std::collections::VecDeque;

static PV: u8 = 0b00000001;
static PH: u8 = 0b00000010;
static PF: u8 = 0b00000100;
static P7: u8 = 0b00001000;
static PL: u8 = 0b00010000;
static PJ: u8 = 0b00100000;
static PX: u8 = 0b00000000;

static RIGHT: u8 = PF | PL | PH;
static LEFT: u8 = P7 | PJ | PH;
static UP: u8 = PV | PL | PJ;
static DOWN: u8 = PV | P7 | PF;
static ALL_NON_OBSTRUCTED: u8 = PV | PH | PF | P7 | PL | PJ;

fn is_onehot(b: u8) -> bool {
    b != 0 && (b & (b - 1)) == 0
}

fn to_u8(c: char) -> u8 {
    match c {
        '|' => PV,
        '-' => PH,
        '.' => ALL_NON_OBSTRUCTED,
        'F' => PF,
        '7' => P7,
        'L' => PL,
        'J' => PJ,
        '#' => PX,
        _ => unreachable!("should not exist"),
    }
}

#[allow(dead_code)]
fn from_u8(b: &u8) -> char {
    match b {
        0b00000001 => '|',
        0b00000010 => '-',
        0b00000100 => 'F',
        0b00001000 => '7',
        0b00010000 => 'L',
        0b00100000 => 'J',
        0b00111111 => '.',
        0b00000000 => '#',
        _ => '?',
    }
}

fn inverse_dir(d: u8) -> u8 {
    if d == RIGHT {
        LEFT
    } else if d == LEFT {
        RIGHT
    } else if d == UP {
        DOWN
    } else if d == DOWN {
        UP
    } else {
        0
    }
}

// | takes 2 microseconds to print.
// - takes 3 microseconds to print.
// F takes 5 microseconds to print.
// 7 takes 7 microseconds to print.
// L takes 11 microseconds to print.
// J takes 13 microseconds to print.

fn base_cost(b: &u8) -> usize {
    match b {
        0b00000001 => 2,
        0b00000010 => 3,
        0b00000100 => 5,
        0b00001000 => 7,
        0b00010000 => 11,
        0b00100000 => 13,
        _ => 0,
    }
}

fn parse_grid(s: &str) -> Vec<Vec<u8>> {
    let grid: Vec<Vec<u8>> = s.lines().map(|l| l.chars().map(to_u8).collect()).collect();
    grid
}

fn calc(grid: &[Vec<u8>]) -> usize {
    let mut total = 0;
    for (r, row) in grid.iter().enumerate() {
        for (c, cell) in row.iter().enumerate() {
            total += base_cost(cell) * (1 + 1000 * c + r);
        }
    }
    total
}

fn first_pass(mut grid: Vec<Vec<u8>>) -> Result<Vec<Vec<u8>>, ()> {
    let mut undetermined_cells = grid
        .iter()
        .enumerate()
        .flat_map(|(r, row)| {
            row.iter().enumerate().filter_map(move |(c, &cell)| {
                if cell != 0 && !is_onehot(cell) {
                    Some((r, c))
                } else {
                    None
                }
            })
        })
        .collect::<VecDeque<_>>();

    let mut changed = true;

    while changed {
        changed = false;

        for _ in 0..undetermined_cells.len() {
            let (r, c) = undetermined_cells.pop_front().unwrap();

            let old = grid[r][c];

            let allowed = [
                (r.wrapping_sub(1), c, UP),
                (r + 1, c, DOWN),
                (r, c.wrapping_sub(1), LEFT),
                (r, c + 1, RIGHT),
            ]
            .into_iter()
            .map(|(nr, nc, dir)| {
                if nr >= grid.len() || nc >= grid[0].len() {
                    return !dir;
                }

                let neighbor = grid[nr][nc];
                let opposite = inverse_dir(dir);

                if neighbor & opposite == 0 {
                    !dir
                } else if neighbor & !opposite == 0 {
                    dir
                } else {
                    ALL_NON_OBSTRUCTED
                }
            })
            .reduce(|a, b| a & b);

            if let Some(a) = allowed {
                grid[r][c] &= a;

                if grid[r][c] == 0 {
                    return Err(());
                }

                if old != grid[r][c] {
                    changed = true;
                }
            }

            if is_onehot(grid[r][c]) {
                continue;
            }

            undetermined_cells.push_back((r, c));
        }
    }

    Ok(grid)
}

fn pick_next_candidate(grid: &[Vec<u8>]) -> Option<(usize, usize)> {
    let mut best = None;
    let mut min = u32::MAX;

    for (r, row) in grid.iter().enumerate() {
        for (c, &cell) in row.iter().enumerate() {
            if cell != 0 && !is_onehot(cell) && cell.count_ones() < min {
                min = cell.count_ones();
                best = Some((r, c));

                if min == 2 {
                    break;
                }
            }
        }
    }

    best
}

#[derive(Clone)]
struct PipeComponents {
    // Nonempty groups store their endpoints first and last; merged groups leave empty slots.
    groups: Vec<Vec<(usize, usize)>>,
    active: Vec<Vec<bool>>,
    total: usize,
}

fn find_pipe_components(grid: &[Vec<u8>], n: usize) -> Option<PipeComponents> {
    let mut visited = vec![vec![false; grid[0].len()]; grid.len()];
    let mut groups = Vec::new();

    let determined = grid.iter().enumerate().flat_map(|(r, row)| {
        row.iter().enumerate().filter_map(
            move |(c, &cell)| {
                if is_onehot(cell) { Some((r, c)) } else { None }
            },
        )
    });

    for (r, c) in determined {
        if visited[r][c] {
            continue;
        }

        let mut stack = vec![(r, c)];

        visited[r][c] = true;
        let mut component = Vec::new();
        let mut ends = Vec::new();

        while let Some((r, c)) = stack.pop() {
            component.push((r, c));

            let neighbors = [
                (r.wrapping_sub(1), c, UP),
                (r, c.wrapping_sub(1), LEFT),
                (r.wrapping_add(1), c, DOWN),
                (r, c.wrapping_add(1), RIGHT),
            ]
            .into_iter()
            .filter(|&(nr, nc, dir)| {
                nr < grid.len()
                    && nc < grid[0].len()
                    && is_onehot(grid[nr][nc])
                    && grid[nr][nc] & inverse_dir(dir) != 0
                    && grid[r][c] & dir != 0
            });

            if neighbors.clone().count() < 2 {
                ends.push((r, c));
            }

            for (nr, nc, _) in neighbors {
                if !visited[nr][nc] {
                    stack.push((nr, nc));
                    visited[nr][nc] = true;
                }
            }
        }

        if ends.is_empty() {
            if component.len() < n {
                return None;
            }
        } else if component.len() > 1 {
            let first = component.iter().position(|&p| p == ends[0]).unwrap();
            component.swap(0, first);
            let last = component.iter().position(|&p| p == ends[1]).unwrap();
            let last_index = component.len() - 1;
            component.swap(last_index, last);
        }
        groups.push(component);
    }

    Some(PipeComponents {
        groups,
        active: visited,
        total: n,
    })
}

fn append_loop(grid: &[Vec<u8>], components: &mut PipeComponents, (r, c): (usize, usize)) -> bool {
    let mut joined = Vec::new();
    for (nr, nc, dir) in [
        (r.wrapping_sub(1), c, UP),
        (r + 1, c, DOWN),
        (r, c.wrapping_sub(1), LEFT),
        (r, c + 1, RIGHT),
    ] {
        if nr >= grid.len()
            || nc >= grid[0].len()
            || !components.active[nr][nc]
            || grid[r][c] & dir == 0
            || grid[nr][nc] & inverse_dir(dir) == 0
        {
            continue;
        }

        let neighbor = (nr, nc);
        let group = components
            .groups
            .iter()
            .position(|group| group.first() == Some(&neighbor) || group.last() == Some(&neighbor))
            .expect("connected pipe must be a component endpoint");
        joined.push((group, neighbor));
    }

    match joined.as_slice() {
        [] => components.groups.push(vec![(r, c)]),
        [(index, neighbor)] => {
            let group = &mut components.groups[*index];
            if group.last() != Some(neighbor) {
                group.reverse();
            }
            group.push((r, c));
        }
        [(a, _), (b, _)] if a == b => {
            let group = &mut components.groups[*a];
            if group.len() + 1 != components.total {
                return false;
            }
            group.push((r, c));
        }
        [(a, left), (b, right)] => {
            let mut first = std::mem::take(&mut components.groups[*a]);
            let mut second = std::mem::take(&mut components.groups[*b]);
            if first.last() != Some(left) {
                first.reverse();
            }
            if second.first() != Some(right) {
                second.reverse();
            }
            first.push((r, c));
            first.extend(second);
            components.groups[*a] = first;
        }
        _ => unreachable!("a pipe has exactly two openings"),
    }

    components.active[r][c] = true;
    true
}

fn propagate(
    grid: &mut [Vec<u8>],
    mut pending: VecDeque<(usize, usize)>,
) -> Result<Vec<(usize, usize)>, ()> {
    let mut determined = Vec::new();
    while let Some((r, c)) = pending.pop_front() {
        let old = grid[r][c];
        if old == PX {
            continue;
        }
        let mut candidates = old;
        for (nr, nc, dir) in [
            (r.wrapping_sub(1), c, UP),
            (r + 1, c, DOWN),
            (r, c.wrapping_sub(1), LEFT),
            (r, c + 1, RIGHT),
        ] {
            let neighbor = if nr < grid.len() && nc < grid[0].len() {
                grid[nr][nc]
            } else {
                PX
            };
            let opposite = inverse_dir(dir);
            if neighbor & opposite == 0 {
                candidates &= !dir;
            } else if neighbor & !opposite == 0 {
                candidates &= dir;
            }
        }

        if candidates != old {
            if candidates == PX {
                return Err(());
            }
            grid[r][c] = candidates;
            if !is_onehot(old) && is_onehot(candidates) {
                determined.push((r, c));
            }
            for (nr, nc) in [
                (r.wrapping_sub(1), c),
                (r + 1, c),
                (r, c.wrapping_sub(1)),
                (r, c + 1),
            ] {
                if nr < grid.len() && nc < grid[0].len() && grid[nr][nc] != PX {
                    pending.push_back((nr, nc));
                }
            }
        }
    }
    Ok(determined)
}

fn fill_cycle(mut grid: Vec<Vec<u8>>) -> Option<Vec<Vec<u8>>> {
    let n = grid.iter().flatten().filter(|&&c| c != PX).count();

    if n == 0 {
        return None;
    }

    let pending = grid
        .iter()
        .enumerate()
        .flat_map(|(r, row)| {
            row.iter()
                .enumerate()
                .filter_map(move |(c, &cell)| (cell != PX).then_some((r, c)))
        })
        .collect();

    propagate(&mut grid, pending).ok()?;
    let components = find_pipe_components(&grid, n)?;
    let mut stack = vec![(grid, components)];

    while let Some((grid, components)) = stack.pop() {
        if let Some((r, c)) = pick_next_candidate(&grid) {
            for pipe in [PV, PH, PF, P7, PL, PJ] {
                if grid[r][c] & pipe != 0 {
                    let mut branch = grid.clone();
                    branch[r][c] = pipe;
                    let pending = VecDeque::from_iter(
                        [
                            (r, c),
                            (r.wrapping_sub(1), c),
                            (r + 1, c),
                            (r, c.wrapping_sub(1)),
                            (r, c + 1),
                        ]
                        .into_iter()
                        .filter(|&(nr, nc)| nr < branch.len() && nc < branch[0].len()),
                    );
                    if let Ok(determined) = propagate(&mut branch, pending) {
                        let mut next_components = components.clone();
                        if std::iter::once((r, c))
                            .chain(determined)
                            .all(|pos| append_loop(&branch, &mut next_components, pos))
                        {
                            stack.push((branch, next_components));
                        }
                    }
                }
            }
        } else {
            return Some(grid);
        }
    }

    None
}

fn main() {
    let input = aoc::read_input_arg(2026, 9).expect("could not read input");

    let grid = parse_grid(&input);
    let grid = first_pass(grid).unwrap();

    let score = calc(&grid);
    println!("Part 1: {}", score);

    let grid = fill_cycle(grid).expect("no valid cycle found");

    println!("Part 2: {}", calc(&grid));
}
