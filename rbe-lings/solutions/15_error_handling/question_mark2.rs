// Practises: the `?` operator on `Result`: unwrap an `Ok`, or return the `Err` early.
// RBE: Error handling → Result → Introducing ?

use std::num::ParseIntError;

// `?` returns early from the *enclosing function*, so that function must return a `Result`
// (or an `Option`) itself.
fn multiply(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let a = a.parse::<i32>()?;
    let b = b.parse::<i32>()?;
    Ok(a * b)
}

fn sum_all(items: &[&str]) -> Result<i32, ParseIntError> {
    let mut total = 0;
    for item in items {
        total += item.trim().parse::<i32>()?;
    }
    Ok(total)
}

fn main() {
    println!("{:?}", multiply("10", "2"));
    println!("{:?}", sum_all(&["1", " 2", "3 "]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multiplies() {
        assert_eq!(multiply("10", "2"), Ok(20));
        assert!(multiply("t", "2").is_err());
    }

    #[test]
    fn sums() {
        assert_eq!(sum_all(&["1", " 2", "3 "]), Ok(6));
        assert_eq!(sum_all(&[]), Ok(0));
        assert_eq!(
            sum_all(&["1", "two", "3"]).unwrap_err().to_string(),
            "invalid digit found in string"
        );
    }
}
