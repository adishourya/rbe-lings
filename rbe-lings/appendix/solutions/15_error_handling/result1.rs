// Practises: `Result<T, E>`: returning `Ok` or `Err` instead of panicking, and handling both.
// RBE: Error handling → Result

use std::num::ParseIntError;

fn multiply(a: &str, b: &str) -> Result<i32, ParseIntError> {
    // Each `parse` may fail; pass its error on to the caller instead of unwrapping.
    match a.parse::<i32>() {
        Ok(a) => match b.parse::<i32>() {
            Ok(b) => Ok(a * b),
            Err(e) => Err(e),
        },
        Err(e) => Err(e),
    }
}

fn describe(result: Result<i32, ParseIntError>) -> String {
    match result {
        Ok(n) => format!("n is {n}"),
        Err(e) => format!("Error: {e}"),
    }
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
