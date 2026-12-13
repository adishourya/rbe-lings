// Practises: boxing errors: `Box<dyn Error>` holds any error type, so different errors can
// share one `Result` type.
// RBE: Error handling → Multiple error types → Boxing errors

use std::error;
use std::fmt;

type Result<T> = std::result::Result<T, Box<dyn error::Error>>;

#[derive(Debug, Clone)]
struct EmptyVec;

impl fmt::Display for EmptyVec {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "invalid first item to double")
    }
}

// TODO: `EmptyVec.into()` below doesn't compile: only types that implement the `Error` trait
// convert into a `Box<dyn Error>`. Implement it (it has `Debug` and `Display` already, and every
// method of `Error` has a default).

fn double_first(vec: &[&str]) -> Result<i32> {
    vec.first()
        .ok_or_else(|| EmptyVec.into())
        .and_then(|s| s.parse::<i32>().map_err(|e| e.into()).map(|i| 2 * i))
}

fn main() {
    for input in [vec!["42", "93"], vec![], vec!["tofu"]] {
        match double_first(&input) {
            Ok(n) => println!("The first doubled is {n}"),
            Err(e) => println!("Error: {e}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok() {
        assert_eq!(double_first(&["42", "93"]).unwrap(), 84);
    }

    #[test]
    fn empty() {
        let err = double_first(&[]).unwrap_err();
        assert_eq!(err.to_string(), "invalid first item to double");
        // The box forgot the concrete type, but you can still ask what it is.
        assert!(err.is::<EmptyVec>());
    }

    #[test]
    fn not_a_number() {
        let err = double_first(&["tofu"]).unwrap_err();
        assert_eq!(err.to_string(), "invalid digit found in string");
        assert!(err.is::<std::num::ParseIntError>());
    }
}
