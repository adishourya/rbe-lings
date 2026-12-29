fn parity(n: i32) -> &'static str {
    // An `if` without `else` has type `()`, so as a value it needs both branches.
    if n % 2 == 0 { "even" } else { "odd" }
}

fn collatz_step(n: u64) -> u64 {
    if n % 2 == 1 { 3 * n + 1 } else { n / 2 }
}

fn size(n: i64) -> &'static str {
    if n < 0 {
        "negative"
    } else if n == 0 {
        "zero"
    } else if n < 10 {
        "small"
    } else {
        "big"
    }
}

fn main() {
    println!("{} {} {}", parity(7), collatz_step(7), size(7));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parities() {
        assert_eq!(parity(4), "even");
        assert_eq!(parity(-3), "odd");
    }

    #[test]
    fn collatz() {
        assert_eq!(collatz_step(6), 3);
        assert_eq!(collatz_step(7), 22);
        assert_eq!(collatz_step(1), 4);
    }

    #[test]
    fn sizes() {
        assert_eq!(size(-5), "negative");
        assert_eq!(size(0), "zero");
        assert_eq!(size(9), "small");
        assert_eq!(size(10), "big");
    }
}
