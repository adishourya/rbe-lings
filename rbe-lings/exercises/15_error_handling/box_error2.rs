// Practises: `?` converts errors with `From::from`, so it works across error types when they
// all convert into the function's error type (here `Box<dyn Error>`).
// RBE: Error handling → Multiple error types → Other uses of ?

use std::error;
use std::fmt;

type Result<T> = std::result::Result<T, Box<dyn error::Error>>;

#[derive(Debug)]
struct EmptyVec;

impl fmt::Display for EmptyVec {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "invalid first item to double")
    }
}

impl error::Error for EmptyVec {}

fn double_first(vec: &[&str]) -> Result<i32> {
    // TODO: rewrite this chain with `?` (two of them) and no `map_err`.
    vec.first()
        .ok_or_else(|| EmptyVec.into())
        .and_then(|s| s.parse::<i32>().map_err(|e| e.into()).map(|i| 2 * i))
}

// TODO: this doesn't compile: the second `?` can't turn a `ParseFloatError` into a
// `ParseIntError`. Change only the return type so that both `?`s work.
fn price(quantity: &str, unit_price: &str) -> std::result::Result<f64, std::num::ParseIntError> {
    let quantity = quantity.parse::<i32>()?;
    let unit_price = unit_price.parse::<f64>()?;
    Ok(f64::from(quantity) * unit_price)
}

fn main() {
    println!("{:?}", double_first(&["42"]).ok());
    match price("3", "abc") {
        Ok(p) => println!("{p}"),
        Err(e) => println!("Error: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doubles() {
        assert_eq!(double_first(&["42", "93"]).unwrap(), 84);
        assert_eq!(
            double_first(&[]).unwrap_err().to_string(),
            "invalid first item to double"
        );
        assert_eq!(
            double_first(&["tofu"]).unwrap_err().to_string(),
            "invalid digit found in string"
        );
    }

    #[test]
    fn prices() {
        assert_eq!(price("3", "2.5").unwrap(), 7.5);
        assert_eq!(
            price("three", "2.5").unwrap_err().to_string(),
            "invalid digit found in string"
        );
        assert_eq!(
            price("3", "abc").unwrap_err().to_string(),
            "invalid float literal"
        );
    }
}
