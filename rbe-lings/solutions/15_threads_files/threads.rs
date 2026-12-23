use std::thread;

/// Something that takes a while.
fn slow_square(n: i32) -> i32 {
    thread::sleep(std::time::Duration::from_millis(50));
    n * n
}

fn slow_squares(numbers: Vec<i32>) -> Vec<i32> {
    let mut workers = Vec::new();
    for n in numbers {
        workers.push(thread::spawn(move || slow_square(n)));
    }
    workers.into_iter().map(|w| w.join().unwrap()).collect()
}

fn parallel_max(list: &[i32], parts: usize) -> Option<i32> {
    if list.is_empty() {
        return None;
    }
    let size = list.len().div_ceil(parts);
    thread::scope(|s| {
        let mut workers = Vec::new();
        for piece in list.chunks(size) {
            workers.push(s.spawn(|| piece.iter().max()));
        }
        workers
            .into_iter()
            .filter_map(|w| w.join().unwrap())
            .max()
            .copied()
    })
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
