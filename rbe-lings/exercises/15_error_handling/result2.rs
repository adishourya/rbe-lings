// Practises: `map` and `and_then` on `Result`, instead of nested `match`es.
// RBE: Error handling → Result → map for Result

use std::num::{ParseFloatError, ParseIntError};

fn multiply(a: &str, b: &str) -> Result<i32, ParseIntError> {
    // TODO: no `match` this time: use `and_then` and `map`.
    todo!()
}

fn to_fahrenheit(celsius: &str) -> Result<f64, ParseFloatError> {
    // TODO: parse the trimmed string as an `f64` and convert it: F = C * 9 / 5 + 32.
    // Use `map`, no `match`.
    todo!()
}

fn main() {
    println!("{:?}", multiply("10", "2"));
    println!("{:?}", multiply("t", "2"));
    println!("{:?}", to_fahrenheit(" 100 "));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multiplies() {
        assert_eq!(multiply("10", "2"), Ok(20));
        assert!(multiply("t", "2").is_err());
        assert!(multiply("2", "t").is_err());
    }

    #[test]
    fn converts() {
        assert_eq!(to_fahrenheit("100"), Ok(212.0));
        assert_eq!(to_fahrenheit(" -40\n"), Ok(-40.0));
        assert_eq!(
            to_fahrenheit("hot").unwrap_err().to_string(),
            "invalid float literal"
        );
    }
}
