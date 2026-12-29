fn is_divisible_by(lhs: i32, rhs: i32) -> bool {
    if rhs == 0 {
        return false;
    }
    // No `;`: a trailing semicolon turns the expression into a statement, the block then
    // evaluates to `()`, and `()` is not a `bool`.
    lhs % rhs == 0
}

fn fizzbuzz(n: i32) -> String {
    // Check 15 first: a multiple of 15 is also a multiple of 3 and 5.
    if is_divisible_by(n, 15) {
        "fizzbuzz".to_string()
    } else if is_divisible_by(n, 3) {
        "fizz".to_string()
    } else if is_divisible_by(n, 5) {
        "buzz".to_string()
    } else {
        n.to_string()
    }
}

fn fizzbuzz_to(n: i32) {
    for i in 1..=n {
        println!("{}", fizzbuzz(i));
    }
}

fn main() {
    fizzbuzz_to(15);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn divisible() {
        assert!(is_divisible_by(10, 5));
        assert!(!is_divisible_by(10, 3));
        assert!(!is_divisible_by(10, 0));
    }

    #[test]
    fn fizz_and_buzz() {
        assert_eq!(fizzbuzz(1), "1");
        assert_eq!(fizzbuzz(9), "fizz");
        assert_eq!(fizzbuzz(10), "buzz");
        assert_eq!(fizzbuzz(30), "fizzbuzz");
    }
}
