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

fn op_(x: f64, y: f64) -> MathResult {
    // Each `?` either unwraps the `Ok` or returns the `Err` from `op_` right away.
    let ratio = checked::div(x, y)?;
    let ln = checked::ln(ratio)?;
    checked::sqrt(ln)
}

fn op(x: f64, y: f64) -> String {
    match op_(x, y) {
        Err(why) => match why {
            MathError::NonPositiveLogarithm => "logarithm of non-positive number",
            MathError::DivisionByZero => "division by zero",
            MathError::NegativeSquareRoot => "square root of negative number",
        }
        .to_string(),
        Ok(value) => value.to_string(),
    }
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
