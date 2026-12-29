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
            // Return the reason instead of producing `inf` or panicking.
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

// 1 / 10 = 0.1, ln(0.1) is negative, so the square root fails: NegativeSquareRoot.
fn op(x: f64, y: f64) -> f64 {
    match checked::div(x, y) {
        Err(why) => panic!("{:?}", why),
        Ok(ratio) => match checked::ln(ratio) {
            Err(why) => panic!("{:?}", why),
            Ok(ln) => match checked::sqrt(ln) {
                Err(why) => panic!("{:?}", why),
                Ok(sqrt) => sqrt,
            },
        },
    }
}

fn main() {
    println!("{}", op(10.0, 1.0));
}

#[cfg(test)]
mod tests {
    use super::checked::{MathError, div, ln, sqrt};
    use super::*;

    #[test]
    fn checked_ops() {
        assert_eq!(div(1.0, 4.0), Ok(0.25));
        assert_eq!(div(1.0, 0.0), Err(MathError::DivisionByZero));
        assert_eq!(sqrt(9.0), Ok(3.0));
        assert_eq!(sqrt(-1.0), Err(MathError::NegativeSquareRoot));
        assert_eq!(ln(1.0), Ok(0.0));
        assert_eq!(ln(0.0), Err(MathError::NonPositiveLogarithm));
    }

    #[test]
    fn op_works() {
        assert!((op(std::f64::consts::E, 1.0) - 1.0).abs() < 1e-12);
    }

    #[test]
    #[should_panic(expected = "NegativeSquareRoot")]
    fn op_fails() {
        op(1.0, 10.0);
    }
}
