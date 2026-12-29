fn find(grid: &[Vec<i32>], target: i32) -> Option<(usize, usize)> {
    let mut found = None;
    let mut row = 0;
    'rows: loop {
        if row == grid.len() {
            break;
        }
        let mut col = 0;
        loop {
            if col == grid[row].len() {
                break;
            }
            if grid[row][col] == target {
                found = Some((row, col));
                // The label names which loop to leave: here the outer one.
                break 'rows;
            }
            col += 1;
        }
        row += 1;
    }
    found
}

fn next_power_of_two(n: u32) -> u32 {
    let mut p = 1;
    // `break p` makes `p` the value of the whole `loop` expression, which is the function's tail.
    loop {
        if p >= n {
            break p;
        }
        p *= 2;
    }
}

fn main() {
    let grid = vec![vec![1, 2], vec![3, 2]];
    println!("{:?} {}", find(&grid, 2), next_power_of_two(100));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_first() {
        let grid = vec![vec![5, 1, 7], vec![7, 7, 0], vec![9, 7, 3]];
        assert_eq!(find(&grid, 7), Some((0, 2)));
        assert_eq!(find(&grid, 9), Some((2, 0)));
        assert_eq!(find(&grid, 4), None);
    }

    #[test]
    fn powers() {
        assert_eq!(next_power_of_two(1), 1);
        assert_eq!(next_power_of_two(5), 8);
        assert_eq!(next_power_of_two(64), 64);
        assert_eq!(next_power_of_two(65), 128);
    }
}
