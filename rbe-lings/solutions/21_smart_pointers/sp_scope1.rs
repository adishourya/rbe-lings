use std::thread;

fn parallel_sum(values: &[i64], workers: usize) -> i64 {
    let chunk = values.len().div_ceil(workers).max(1);
    // Every thread spawned on `s` is joined before `scope` returns, so the threads can't
    // outlive `values` and may borrow it. Joining inside the scope gets us the results.
    thread::scope(|s| {
        let handles: Vec<_> = values
            .chunks(chunk)
            .map(|part| s.spawn(move || part.iter().sum::<i64>()))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    })
}

fn parallel_max(values: &[i64], workers: usize) -> Option<i64> {
    let chunk = values.len().div_ceil(workers).max(1);
    thread::scope(|s| {
        let handles: Vec<_> = values
            .chunks(chunk)
            .map(|part| s.spawn(move || part.iter().copied().max()))
            .collect();
        // Each chunk is non-empty, but `filter_map` keeps this correct even if one weren't.
        handles.into_iter().filter_map(|h| h.join().unwrap()).max()
    })
}

fn main() {
    let values: Vec<i64> = (1..=100).collect();
    println!(
        "{} {:?}",
        parallel_sum(&values, 4),
        parallel_max(&values, 4)
    );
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
