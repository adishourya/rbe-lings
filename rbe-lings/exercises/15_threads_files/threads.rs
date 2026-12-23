use std::thread;

// TODO:
// - `slow_squares(numbers)`: one thread for each number. The results must be in the same order as
//   the numbers.
// - `parallel_max(list, parts)`: the largest number, with up to `parts` threads, each for one
//   piece of the list. Nothing may be copied, so use a scope. (`list.chunks(size)` gives the
//   pieces, and `len.div_ceil(parts)` rounds up.)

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
