use std::thread;

const NCHUNKS: usize = 4;

const DATA: &str = "86967897737416471853297327050364959
11861322575564723963297542624962850
70856234701860851907960690014725639
38397966707106094172783238747669219";

fn chunk(data: &str) -> Vec<String> {
    let digits: Vec<char> = data.chars().filter(|c| !c.is_whitespace()).collect();
    // Round the chunk size up so that at most NCHUNKS chunks come out; `max(1)` because
    // `chunks(0)` panics.
    let size = digits.len().div_ceil(NCHUNKS).max(1);
    digits.chunks(size).map(|c| c.iter().collect()).collect()
}

fn map_reduce(data: &str) -> (u32, usize) {
    // Map: each thread owns its chunk (a `String`), so nothing borrowed crosses into a thread.
    let children: Vec<_> = chunk(data)
        .into_iter()
        .map(|segment| {
            thread::spawn(move || -> u32 {
                segment
                    .chars()
                    .map(|c| c.to_digit(10).expect("should be a digit"))
                    .sum()
            })
        })
        .collect();
    let threads = children.len();
    // Reduce.
    let sum = children.into_iter().map(|c| c.join().unwrap()).sum();
    (sum, threads)
}

fn main() {
    let (sum, threads) = map_reduce(DATA);
    println!("Final sum result: {sum} (using {threads} threads)");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sequential(data: &str) -> u32 {
        data.chars().filter_map(|c| c.to_digit(10)).sum()
    }

    #[test]
    fn chunks() {
        let chunks = chunk("12 34 56 78");
        assert_eq!(chunks.len(), NCHUNKS);
        assert_eq!(chunks.concat(), "12345678");
        assert_eq!(chunk("1 2"), ["1", "2"]);
        assert!(chunk("  \n ").is_empty());
    }

    #[test]
    fn sums() {
        assert_eq!(map_reduce(DATA), (sequential(DATA), NCHUNKS));
    }

    #[test]
    fn many_spaces_few_threads() {
        // 2000 one-digit segments must not mean 2000 threads.
        let data = "7 ".repeat(2000);
        assert_eq!(map_reduce(&data), (7 * 2000, NCHUNKS));
        assert_eq!(map_reduce(""), (0, 0));
    }
}
