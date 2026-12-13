// Practises: wrapping errors in your own enum: `Display`, `Error::source`, and `From` so that
// `?` converts the wrapped error for you.
// RBE: Error handling → Multiple error types → Wrapping errors

use std::error;
use std::fmt;
use std::num::ParseIntError;

type Result<T> = std::result::Result<T, DoubleError>;

#[derive(Debug)]
enum DoubleError {
    EmptyVec,
    // Keep the original error inside: callers can still inspect it.
    Parse(ParseIntError),
}

impl fmt::Display for DoubleError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            DoubleError::EmptyVec => write!(f, "please use a vector with at least one element"),
            // Don't repeat the inner message here: it is reachable through `source`.
            DoubleError::Parse(..) => write!(f, "the provided string could not be parsed as int"),
        }
    }
}

impl error::Error for DoubleError {
    // `source` is the error that caused this one, if any; tools walk this chain to report it.
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match self {
            DoubleError::EmptyVec => None,
            // `e` is a `&ParseIntError`; it coerces to `&dyn Error` automatically.
            DoubleError::Parse(e) => Some(e),
        }
    }
}

// This is what lets `?` turn a `ParseIntError` into a `DoubleError`.
impl From<ParseIntError> for DoubleError {
    fn from(err: ParseIntError) -> DoubleError {
        DoubleError::Parse(err)
    }
}

fn double_first(vec: &[&str]) -> Result<i32> {
    let first = vec.first().ok_or(DoubleError::EmptyVec)?;
    let parsed = first.parse::<i32>()?;
    Ok(2 * parsed)
}

fn main() {
    for input in [vec!["42", "93"], vec![], vec!["tofu"]] {
        match double_first(&input) {
            Ok(n) => println!("The first doubled is {n}"),
            Err(e) => {
                print!("Error: {e}");
                if let Some(source) = error::Error::source(&e) {
                    print!(" (caused by: {source})");
                }
                println!();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    #[test]
    fn ok() {
        assert_eq!(double_first(&["42"]).unwrap(), 84);
    }

    #[test]
    fn empty() {
        let err = double_first(&[]).unwrap_err();
        assert!(matches!(err, DoubleError::EmptyVec));
        assert_eq!(
            err.to_string(),
            "please use a vector with at least one element"
        );
        assert!(err.source().is_none());
    }

    #[test]
    fn parse() {
        let err = double_first(&["tofu"]).unwrap_err();
        assert!(matches!(err, DoubleError::Parse(_)));
        assert_eq!(
            err.to_string(),
            "the provided string could not be parsed as int"
        );
        assert_eq!(
            err.source().unwrap().to_string(),
            "invalid digit found in string"
        );
    }
}
