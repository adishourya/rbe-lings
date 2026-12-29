// GOAL
//   Divide work over threads.
//
// DO
//   1. Write `slow_squares(numbers)`: it takes a `Vec<i32>`, and starts one thread for each number
//      that calls `slow_square`. It gives back a `Vec<i32>` with the results, in the same order as
//      the numbers.
//   2. Write `parallel_max(list, parts)`: it takes a `&[i32]` and a usize, and gives back the
//      largest number as an `Option<i32>`, or None for an empty list. Up to `parts` threads each
//      look through one piece of the list. (`list.chunks(size)` gives the pieces, and
//      `list.len().div_ceil(parts)` the size, rounded up. A size of 0 isn't allowed.)
//
// RULES
//   - Don't copy the list in `parallel_max`: use `thread::scope`.
//   - Leave `slow_square`, `main` and the tests as they are.
//
// PRINTS, when it's right
//   [1, 4, 9, 16]
//   Some(9)
//
// `rbe` also runs the tests at the bottom of this file.

use std::thread;

/// Something that takes a while.
fn slow_square(n: i32) -> i32 {
    thread::sleep(std::time::Duration::from_millis(50));
    n * n
}

fn main() {
    println!("{:?}", slow_squares(vec![1, 2, 3, 4]));
    println!("{:?}", parallel_max(&[3, 9, 4, 1, 7], 2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let start = std::time::Instant::now();
        assert_eq!(
            slow_squares((1..=10).collect()),
            vec![1, 4, 9, 16, 25, 36, 49, 64, 81, 100]
        );
        assert!(
            start.elapsed().as_millis() < 400,
            "one after the other? That takes 500 ms"
        );
        assert_eq!(parallel_max(&[3, 9, 4, 1, 7], 2), Some(9));
        assert_eq!(parallel_max(&[5], 4), Some(5));
        assert_eq!(parallel_max(&[], 4), None);
    }
}
