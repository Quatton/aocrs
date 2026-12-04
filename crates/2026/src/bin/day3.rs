fn is_first_coord_valid(grid: &[Vec<char>], r: usize, c: usize) -> bool {
    grid[r][c] == '#'
}

fn is_size_valid(grid: &[Vec<char>], r: usize, c: usize, size: usize) -> bool {
    r + size < grid.len() && c + size < grid[0].len()
}

fn can_make_square(grid: &[Vec<char>], r: usize, c: usize, size: usize) -> bool {
    let tr = r + size;
    let bc = c + size;
    grid[tr][bc] == '#' && grid[r][bc] == '#' && grid[tr][c] == '#' && grid[r][c] == '#'
}

fn can_make_square_with_offset_pair(
    grid: &[Vec<char>],
    r: usize,
    c: usize,
    offset_sum: usize,
    right_column_offset: usize,
) -> bool {
    let rright = r + offset_sum - right_column_offset;
    let cright = c + right_column_offset;

    let rbottom = r + offset_sum;
    let cbottom = c + 2 * right_column_offset - offset_sum;

    let rleft = r + right_column_offset;
    let cleft = c + right_column_offset - offset_sum;

    grid[rright][cright] == '#' && grid[rbottom][cbottom] == '#' && grid[rleft][cleft] == '#'
}

fn main() {
    let input = aoc::read_input_arg(2026, 3).expect("could not read input");

    let inputs = input.split("\n\n").collect::<Vec<_>>();

    for input_item in inputs {
        let grid = input_item
            .lines()
            .map(|l| l.chars().collect::<Vec<_>>())
            .collect::<Vec<_>>();

        let max_row = grid.len();
        let mut square_count = 0;
        let mut rotated_square_count = 0;

        for r in 0..max_row {
            let max_col = grid[r].len();
            for c in 0..max_col {
                if !is_first_coord_valid(&grid, r, c) {
                    continue;
                }
                for size in 1.. {
                    if !is_size_valid(&grid, r, c, size) {
                        break;
                    }

                    if can_make_square(&grid, r, c, size) {
                        square_count += 1;
                    }
                }

                for offset_sum in 1.. {
                    let bottom_row = r + offset_sum;
                    if bottom_row >= max_row {
                        break;
                    }

                    let right_most_col = (c + offset_sum).min(max_col - 1);
                    let right_most_col_offset = right_most_col - c;

                    let left_most_col = c.saturating_sub(offset_sum - 1);
                    let left_most_col_offset = c - left_most_col;
                    let right_col_offset_when_left_most = offset_sum - left_most_col_offset;

                    if right_col_offset_when_left_most > right_most_col_offset {
                        break;
                    }

                    for right_column_offset in
                        right_col_offset_when_left_most..=right_most_col_offset
                    {
                        if can_make_square_with_offset_pair(
                            &grid,
                            r,
                            c,
                            offset_sum,
                            right_column_offset,
                        ) {
                            rotated_square_count += 1;
                        }
                    }
                }
            }
        }

        println!("Part 1: {}", square_count);
        println!("Part 2: {}", rotated_square_count);
    }
}
