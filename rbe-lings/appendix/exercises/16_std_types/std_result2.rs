// Practises: the `?` operator: unwrap an `Ok`, or return the `Err` from the function early.
// It flattens the "match pyramid" from the previous exercise.
// RBE: Std library types → Result → ?
//
// TODO: write `op_` using `?`: three lines, no `match`. Then write `op`, which turns the result
// into a message with one `match`.

mod checked {
    #[derive(Debug, PartialEq)]
    pub enum MathError {
        DivisionByZero,
        NonPositiveLogarithm,
        NegativeSquareRoot,
    }

    pub type MathResult = Result<f64, MathError>;

    pub fn div(x: f64, y: f64) -> MathResult {
        if y == 0.0 {
            Err(MathError::DivisionByZero)
        } else {
            Ok(x / y)
        }
    }

    pub fn sqrt(x: f64) -> MathResult {
        if x < 0.0 {
            Err(MathError::NegativeSquareRoot)
        } else {
            Ok(x.sqrt())
        }
    }

    pub fn ln(x: f64) -> MathResult {
        if x <= 0.0 {
            Err(MathError::NonPositiveLogarithm)
        } else {
            Ok(x.ln())
        }
    }
}

use checked::{MathError, MathResult};

// `sqrt(ln(x / y))`, passing any error straight back to the caller.
fn op_(x: f64, y: f64) -> MathResult {
    todo!()
}

// The square root as text, or one of:
//   "logarithm of non-positive number", "division by zero", "square root of negative number"
fn op(x: f64, y: f64) -> String {
    todo!()
}

fn main() {
    println!("{}", op(1.0, 10.0));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_pass_through() {
        assert_eq!(op_(1.0, 0.0), Err(MathError::DivisionByZero));
        assert_eq!(op_(0.0, 1.0), Err(MathError::NonPositiveLogarithm));
        assert_eq!(op_(1.0, 10.0), Err(MathError::NegativeSquareRoot));
        assert_eq!(op_(1.0, 1.0), Ok(0.0));
    }

    #[test]
    fn messages() {
        assert_eq!(op(1.0, 10.0), "square root of negative number");
        assert_eq!(op(-1.0, 1.0), "logarithm of non-positive number");
        assert_eq!(op(5.0, 0.0), "division by zero");
        assert_eq!(op(1.0, 1.0), "0");
    }
}
