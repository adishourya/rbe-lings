// Practises: `Result<T, E>`: returning `Ok` or `Err` instead of panicking, and handling both.
// RBE: Error handling → Result

use std::num::ParseIntError;

fn multiply(a: &str, b: &str) -> Result<i32, ParseIntError> {
    // TODO: parse both strings with `.parse::<i32>()` and return their product. Use `match`,
    // and if a parse fails, return its error (don't unwrap).
    todo!()
}

fn describe(result: Result<i32, ParseIntError>) -> String {
    // TODO: "n is <n>" for an `Ok`, "Error: <error>" for an `Err` (errors implement `Display`).
    todo!()
}

fn main() {
    println!("{}", describe(multiply("10", "2")));
    println!("{}", describe(multiply("t", "2")));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok() {
        assert_eq!(multiply("10", "2"), Ok(20));
        assert_eq!(describe(multiply("-3", "3")), "n is -9");
    }

    #[test]
    fn errors() {
        assert!(multiply("t", "2").is_err());
        assert_eq!(
            multiply("2", "x").unwrap_err().to_string(),
            "invalid digit found in string"
        );
        assert_eq!(
            describe(multiply("", "1")),
            "Error: cannot parse integer from empty string"
        );
    }
}
