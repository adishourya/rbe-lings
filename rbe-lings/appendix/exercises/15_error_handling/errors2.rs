// Practises: defining your own error type, implementing `Display` for it, and converting other
// failures into it with `ok_or` and `map_err`.
// RBE: Error handling → Multiple error types → Defining an error type

use std::fmt;

#[derive(Debug, Clone, PartialEq)]
struct DoubleError;

// TODO: implement `fmt::Display` for `DoubleError`: the message is "invalid first item to double".

type Result<T> = std::result::Result<T, DoubleError>;

fn double_first(vec: &[&str]) -> Result<i32> {
    // TODO: double the first item. Both "no first item" and "not a number" become `DoubleError`:
    // turn the `Option` into a `Result` with `ok_or`, and replace the `ParseIntError` with
    // `map_err`.
    todo!()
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
