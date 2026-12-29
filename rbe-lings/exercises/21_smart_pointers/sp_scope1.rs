// GOAL
//   Practise `thread::scope` to let threads borrow from the caller's stack, instead of `move` +
//   `Arc` + `'static`; joining scoped threads to collect their results.
//
// DO
//   1. `parallel_sum` doesn't compile: "borrowed data escapes outside of function" (a
//      `thread::spawn` closure must be `'static`, but it borrows `values`). Rewrite it with
//      `thread::scope`, keeping the borrow: no `Arc`, no copying the data.
//   2. Fill in `parallel_max` the same way.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   5050 Some(100)
//   100
//
// `rbe` also runs the tests at the bottom of this file.

use std::thread;

// Splits `values` into `workers` chunks (the last may be shorter) and sums them in parallel.
fn parallel_sum(values: &[i64], workers: usize) -> i64 {
    let chunk = values.len().div_ceil(workers).max(1);
    let handles: Vec<_> = values
        .chunks(chunk)
        .map(|part| thread::spawn(move || part.iter().sum::<i64>()))
        .collect();
    handles.into_iter().map(|h| h.join().unwrap()).sum()
}

// The largest value, computed with up to `workers` threads. `None` for an empty slice.
fn parallel_max(values: &[i64], workers: usize) -> Option<i64> {
    todo!()
}

fn main() {
    let values: Vec<i64> = (1..=100).collect();
    println!(
        "{} {:?}",
        parallel_sum(&values, 4),
        parallel_max(&values, 4)
    );
    // `values` is still ours: the threads only borrowed it.
    println!("{}", values.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums() {
        let v: Vec<i64> = (1..=1000).collect();
        for workers in [1, 2, 3, 7, 2000] {
            assert_eq!(parallel_sum(&v, workers), 500_500);
        }
        assert_eq!(parallel_sum(&[], 4), 0);
    }

    #[test]
    fn maxes() {
        let v: Vec<i64> = (0..1000).map(|i| (i * 7919) % 1009 - 500).collect();
        let expected = v.iter().copied().max();
        for workers in [1, 2, 5, 64] {
            assert_eq!(parallel_max(&v, workers), expected);
        }
        assert_eq!(parallel_max(&[-3], 8), Some(-3));
        assert_eq!(parallel_max(&[], 8), None);
    }
}
