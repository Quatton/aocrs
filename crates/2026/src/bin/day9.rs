use std::collections::{BinaryHeap, VecDeque};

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

fn num_choices(b: u8) -> usize {
    b.count_ones() as usize
}

fn next_choice(b: u8, prev: u8) -> u8 {
    let masked_b = b & !prev;
    masked_b & (!masked_b + 1)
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

fn find_loop(grid: &[Vec<u8>], n: usize) -> bool {
    let mut visited = vec![vec![false; grid[0].len()]; grid.len()];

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
        let mut size = 0;
        let mut closed = true;

        while let Some((r, c)) = stack.pop() {
            size += 1;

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
                closed = false;
            }

            for (nr, nc, _) in neighbors {
                if !visited[nr][nc] {
                    stack.push((nr, nc));
                    visited[nr][nc] = true;
                }
            }
        }

        if closed && size < n {
            return true;
        }
    }

    false
}

fn fill_cycle(grid: Vec<Vec<u8>>) -> Vec<Vec<u8>> {
    // we pick undetermined cells
    // pick one of its candidate randomly
    // prune its children
    // do first pass
    // make sure there is no small loops
    // repeat until solved

    let grid_backup = grid.clone();
    let n = grid.iter().flatten().filter(|&&c| c != 0).count();

    let mut stack = vec![grid];

    while let Some(grid_next) = stack.pop() {
        let grid_next = first_pass(grid_next);
        let contradiction_or_small_loop = match &grid_next {
            Err(_) => true,
            Ok(g) => find_loop(g, n),
        };
        if contradiction_or_small_loop {
            continue;
        }

        let grid_next = grid_next.unwrap();

        if let Some((r, c)) = pick_next_candidate(&grid_next) {
            for pipe in [PV, PH, PF, P7, PL, PJ] {
                if grid_next[r][c] & pipe != 0 {
                    let mut branch = grid_next.clone();
                    branch[r][c] = pipe;
                    stack.push(branch);
                }
            }
        } else {
            return grid_next;
        }
    }

    grid_backup
}

fn main() {
    let input = aoc::read_input_arg(2026, 9).expect("could not read input");

    let grid = parse_grid(&input);
    let grid = first_pass(grid).unwrap();

    let score = calc(&grid);
    println!("Part 1: {}", score);

    let grid = fill_cycle(grid);

    println!("Part 2: {}", calc(&grid));
}
