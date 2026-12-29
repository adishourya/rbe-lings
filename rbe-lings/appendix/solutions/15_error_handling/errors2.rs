// Practises: defining your own error type, implementing `Display` for it, and converting other
// failures into it with `ok_or` and `map_err`.
// RBE: Error handling → Multiple error types → Defining an error type

use std::fmt;

#[derive(Debug, Clone, PartialEq)]
struct DoubleError;

// An error's `Display` is the message for users; `Debug` is for programmers.
impl fmt::Display for DoubleError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "invalid first item to double")
    }
}

type Result<T> = std::result::Result<T, DoubleError>;

fn double_first(vec: &[&str]) -> Result<i32> {
    vec.first()
        // `ok_or` turns `None` into our error...
        .ok_or(DoubleError)
        .and_then(|s| {
            s.parse::<i32>()
                // ...and `map_err` replaces the `ParseIntError` with it.
                .map_err(|_| DoubleError)
                .map(|i| 2 * i)
        })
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
    fn message() {
        assert_eq!(DoubleError.to_string(), "invalid first item to double");
    }

    #[test]
    fn doubles() {
        assert_eq!(double_first(&["42", "93"]), Ok(84));
        assert_eq!(double_first(&[]), Err(DoubleError));
        assert_eq!(double_first(&["tofu"]), Err(DoubleError));
    }
}
