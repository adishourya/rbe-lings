// Practises: function signatures, early `return`, the last expression as the return value,
// functions returning `()`.
// RBE: Functions
//
// TODO: `is_divisible_by` doesn't compile. Read the error: what does the `;` at the end of the
// last line do to the value the function returns? Then fill in `fizzbuzz`.

fn is_divisible_by(lhs: i32, rhs: i32) -> bool {
    // Corner case: early return.
    if rhs == 0 {
        return false;
    }
    lhs % rhs == 0;
}

// "fizzbuzz" if `n` is divisible by 15, "fizz" if by 3, "buzz" if by 5, otherwise `n` itself.
// Use `is_divisible_by`.
fn fizzbuzz(n: i32) -> String {
    todo!()
}

// No `-> T`: this function returns the unit type `()`.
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
