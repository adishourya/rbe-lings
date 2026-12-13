// Practises: `while` loops that run as long as a condition holds.
// RBE: Flow of Control → while

// The sum of the decimal digits of n: 1234 -> 1 + 2 + 3 + 4 = 10.
fn digit_sum(n: u64) -> u64 {
    let mut n = n;
    let mut sum = 0;
    // TODO: while there are digits left, add the last one (`n % 10`) and drop it (`n / 10`).
    sum
}

// How many Collatz steps it takes to reach 1: halve even numbers, map odd n to 3n + 1.
fn collatz_steps(n: u64) -> u32 {
    // TODO: a `while` loop that counts steps until n is 1.
    todo!()
}

fn main() {
    println!("{} {}", digit_sum(1234), collatz_steps(27));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits() {
        assert_eq!(digit_sum(1234), 10);
        assert_eq!(digit_sum(0), 0);
        assert_eq!(digit_sum(99999), 45);
    }

    #[test]
    fn collatz() {
        assert_eq!(collatz_steps(1), 0);
        assert_eq!(collatz_steps(6), 8);
        assert_eq!(collatz_steps(27), 111);
    }
}
