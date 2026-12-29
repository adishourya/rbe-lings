// Practises: map-reduce over threads: split the data, sum each piece in its own thread ("map"),
// then join and add the partial sums ("reduce"). This is the page's assignment: the number of
// threads must not depend on how the input happens to be spaced.
// RBE: Std misc → Threads → Testcase: map-reduce
//
// Fill in the `todo!()`s.

use std::thread;

// The most threads we are willing to spawn, whatever the input looks like.
const NCHUNKS: usize = 4;

const DATA: &str = "86967897737416471853297327050364959
11861322575564723963297542624962850
70856234701860851907960690014725639
38397966707106094172783238747669219";

// TODO: drop all whitespace, then split the digits into at most `NCHUNKS` chunks of (nearly)
// equal size. Empty input gives no chunks.
// Hint: with `digits: Vec<char>`, `digits.chunks(size)` yields `&[char]` slices.
fn chunk(data: &str) -> Vec<String> {
    todo!()
}

// TODO: spawn one thread per chunk; each sums its digits (`c.to_digit(10)`). Then join them and
// add up the results. Return (sum, number of threads spawned).
fn map_reduce(data: &str) -> (u32, usize) {
    todo!()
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
