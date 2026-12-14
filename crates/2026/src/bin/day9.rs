use std::collections::{HashMap, VecDeque};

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

fn dir_to_u8(d: (i32, i32)) -> u8 {
    match d {
        (0, 1) => RIGHT,
        (0, -1) => LEFT,
        (1, 0) => DOWN,
        (-1, 0) => UP,
        _ => 0,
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

fn get_neighbors_with_accept_and_forward_dir(
    grid: &[Vec<u8>],
    r: usize,
    c: usize,
    incoming_dir: u8,
    visited: &[Vec<bool>],
) -> Vec<(usize, usize, u8, u8)> {
    [
        (r.wrapping_sub(1), c, DOWN, UP),
        (r + 1, c, UP, DOWN),
        (r, c.wrapping_sub(1), RIGHT, LEFT),
        (r, c + 1, LEFT, RIGHT),
    ]
    .iter()
    .filter(|&&(nr, nc, must_accept, forward_dir)| {
        nr < grid.len()
            && nc < grid[0].len()
            && (!visited[nr][nc] || (nr, nc) == (0, 0))
            && grid[nr][nc] & must_accept != 0
            && grid[r][c] & incoming_dir & forward_dir != 0
    })
    .copied()
    .collect()
}

struct Grid {
    grid: Vec<Vec<u8>>,
    nrow: usize,
    ncol: usize,
    unobstructed_size: usize,
}

impl std::fmt::Debug for Grid {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        for row in &self.grid {
            for &b in row {
                write!(f, "{}", from_u8(&b))?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

fn first_pass(grid: &mut [Vec<u8>]) -> Result<HashMap<(usize, usize), u8>, ()> {
    let mut changed = true;

    let mut undetermined = VecDeque::from_iter(grid.iter().enumerate().flat_map(|(r, row)| {
        row.iter().enumerate().filter_map(
            move |(c, &v)| {
                if !is_onehot(v) { Some((r, c)) } else { None }
            },
        )
    }));

    let mut undo = HashMap::new();

    while changed {
        changed = false;

        let committed_len = undetermined.len();

        for _ in 0..committed_len {
            let (r, c) = undetermined.pop_front().unwrap();
            let old = grid[r][c];
            if remove_blocked_path(grid, r, c) {
                undo.entry((r, c)).or_insert(old);
                changed = true;
            }

            if enforce_path_pair(grid, r, c)? {
                undo.entry((r, c)).or_insert(old);
                changed = true;
            }

            if !is_onehot(grid[r][c]) {
                undetermined.push_back((r, c));
            }
        }
    }

    Ok(undo)
}

fn get_neighbors(grid: &mut [Vec<u8>], r: usize, c: usize) -> [u8; 4] {
    let top = if r > 0 { grid[r - 1][c] } else { 0 };
    let left = if c > 0 { grid[r][c - 1] } else { 0 };
    let right = if c + 1 < grid[0].len() {
        grid[r][c + 1]
    } else {
        0
    };
    let bottom = if r + 1 < grid.len() {
        grid[r + 1][c]
    } else {
        0
    };
    [top, right, bottom, left]
}

fn remove_blocked_path(grid: &mut [Vec<u8>], r: usize, c: usize) -> bool {
    let [top, right, bottom, left] = get_neighbors(grid, r, c);

    let original = grid[r][c];
    if (top & DOWN) == 0 {
        grid[r][c] &= !UP;
    }
    if (right & LEFT) == 0 {
        grid[r][c] &= !RIGHT;
    }
    if (bottom & UP) == 0 {
        grid[r][c] &= !DOWN;
    }
    if (left & RIGHT) == 0 {
        grid[r][c] &= !LEFT;
    }
    original != grid[r][c]
}

fn enforce_path_pair(grid: &mut [Vec<u8>], r: usize, c: usize) -> Result<bool, ()> {
    let [top, right, bottom, left] = get_neighbors(grid, r, c);

    let original = grid[r][c];

    if is_onehot(left) && left & RIGHT != 0 {
        if is_onehot(top) && top & DOWN != 0 {
            grid[r][c] &= PJ;
        } else if is_onehot(bottom) && bottom & UP != 0 {
            grid[r][c] &= P7;
        } else if is_onehot(right) && right & LEFT != 0 {
            grid[r][c] &= PH;
        }
    } else if is_onehot(top) && top & DOWN != 0 {
        if is_onehot(bottom) && bottom & UP != 0 {
            grid[r][c] &= PV;
        } else if is_onehot(right) && right & LEFT != 0 {
            grid[r][c] &= PL;
        }
    } else if is_onehot(bottom) && bottom & UP != 0 && is_onehot(right) && right & LEFT != 0 {
        grid[r][c] &= PF;
    }

    if original != 0 && grid[r][c] == 0 {
        Err(())
    } else {
        Ok(original != grid[r][c])
    }
}

impl Grid {
    fn from_str(s: &str) -> Self {
        let grid: Vec<Vec<u8>> = s.lines().map(|l| l.chars().map(to_u8).collect()).collect();
        let nrow = grid.len();
        let ncol = grid[0].len();
        Self {
            unobstructed_size: grid
                .iter()
                .flat_map(|r| r.iter())
                .filter(|&&b| b != PX)
                .count(),
            grid,
            nrow,
            ncol,
        }
    }

    fn fill_cycle(&mut self) {
        let start = (0, 0); // since top left is guaranteed to be F, we can mostly always start here. unless it's obstructed but mine is not.
        let mut path = vec![start];
        let mut visited = vec![vec![false; self.ncol]; self.nrow];
        let mut overlay = self.grid.clone();
        visited[0][0] = true;

        let _ = self.fill_cycle_inner(
            ALL_NON_OBSTRUCTED,
            start,
            &mut path,
            &mut visited,
            &mut overlay,
        );

        for window in path.windows(3) {
            let [before, curr, after] = [window[0], window[1], window[2]];

            // convert to i32 because im tired.
            let (br, bc) = (before.0 as i32, before.1 as i32);
            let (cr, cc) = (curr.0 as i32, curr.1 as i32);
            let (ar, ac) = (after.0 as i32, after.1 as i32);

            let incoming_dir = (br - cr, bc - cc);
            let outgoing_dir = (ar - cr, ac - cc);

            let incoming_dir = dir_to_u8(incoming_dir);
            let outgoing_dir = dir_to_u8(outgoing_dir);

            self.grid[cr as usize][cc as usize] = incoming_dir & outgoing_dir;
        }
    }

    fn fill_cycle_inner(
        &mut self,
        incoming_dir: u8,
        curr: (usize, usize),
        path: &mut Vec<(usize, usize)>,
        visited: &mut Vec<Vec<bool>>,
        overlay: &mut Vec<Vec<u8>>,
    ) -> Result<bool, ()> {
        let (r, c) = curr;

        if curr == (0, 0) && path.len() > 1 {
            return Ok(path.len() == self.unobstructed_size + 1);
        }

        let neighbors =
            get_neighbors_with_accept_and_forward_dir(overlay, r, c, incoming_dir, visited);

        let backup = overlay[r][c];

        for &(nr, nc, must_accept, forward_dir) in &neighbors {
            visited[nr][nc] = true;
            path.push((nr, nc));

            overlay[r][c] = backup & incoming_dir & forward_dir;
            let undo = first_pass(overlay);

            if let Ok(_) = undo
                && let Ok(success) =
                    self.fill_cycle_inner(must_accept, (nr, nc), path, visited, overlay)
                && success
            {
                return Ok(true);
            }

            path.pop();
            visited[nr][nc] = false;

            if let Ok(undo) = undo {
                for ((ur, uc), val) in undo {
                    overlay[ur][uc] = val;
                }
            }
        }

        overlay[r][c] = backup;

        Ok(false)
    }

    fn calc(&self) -> usize {
        let mut total = 0;
        for (r, row) in self.grid.iter().enumerate() {
            for (c, cell) in row.iter().enumerate() {
                total += base_cost(cell) * (1 + 1000 * c + r);
            }
        }
        total
    }
}

fn main() {
    let input = aoc::read_input_arg(2026, 9).expect("could not read input");

    let mut grid = Grid::from_str(&input);
    let _ = first_pass(&mut grid.grid);
    // println!("{:?}", grid);

    let score = grid.calc();
    println!("Part 1: {}", score);

    grid.fill_cycle();

    // println!("{:?}", grid);
    println!("Part 2: {}", grid.calc());
}
