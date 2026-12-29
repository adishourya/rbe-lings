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
    // `?` means "unwrap, or `return Err(From::from(err))`", and there is a `From` impl from any
    // `Error` type to `Box<dyn Error>`. So no `map_err` is needed.
    let first = vec.first().ok_or(EmptyVec)?;
    let parsed = first.parse::<i32>()?;
    Ok(2 * parsed)
}

// A `ParseIntError` and a `ParseFloatError` from the same function: with a concrete error type
// in the signature, one of the two `?`s couldn't convert. With `Box<dyn Error>`, both can.
fn price(quantity: &str, unit_price: &str) -> Result<f64> {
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
