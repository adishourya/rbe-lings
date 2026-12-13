// Practises: `map` and `and_then` on `Result`, instead of nested `match`es.
// RBE: Error handling → Result → map for Result

use std::num::{ParseFloatError, ParseIntError};

fn multiply(a: &str, b: &str) -> Result<i32, ParseIntError> {
    // `and_then` because the closure itself returns a `Result`; `map` for the final, infallible
    // multiplication. An `Err` from either parse skips the rest and comes out unchanged.
    a.parse::<i32>()
        .and_then(|a| b.parse::<i32>().map(|b| a * b))
}

fn to_fahrenheit(celsius: &str) -> Result<f64, ParseFloatError> {
    celsius.trim().parse::<f64>().map(|c| c * 9.0 / 5.0 + 32.0)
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
