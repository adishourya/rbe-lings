fn digit_sum(n: u64) -> u64 {
    let mut n = n;
    let mut sum = 0;
    while n > 0 {
        sum += n % 10;
        n /= 10;
    }
    sum
}

fn collatz_steps(n: u64) -> u32 {
    let mut n = n;
    let mut steps = 0;
    // The condition is checked before each pass, so n == 1 takes zero steps.
    while n != 1 {
        n = if n % 2 == 1 { 3 * n + 1 } else { n / 2 };
        steps += 1;
    }
    steps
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
