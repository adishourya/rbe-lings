// GOAL
//   Make an error type of your own that works together with `?` and with other errors.
//
// DO
//   1. Make an enum `OrderError` with `BadLine(String)`, `BadNumber(ParseIntError)` and `SoldOut`,
//      and derive Debug for it.
//   2. Implement `Display` for it: "can't read: " and the line, "bad number: " and the inner
//      error, or "sold out".
//   3. Implement `Error` for it, and `From<ParseIntError>`, so that `?` turns a ParseIntError into
//      a BadNumber.
//   4. Write `order(line, stock)`: it gives back a `Result<i32, OrderError>`. "tea x 3" gives
//      Ok(3). Without " x " it's a BadLine, if the part after it isn't a number a BadNumber, and
//      if it's more than `stock` it's SoldOut.
//   5. Write `total(lines, stock)`: it takes a `&[&str]` and gives back a
//      `Result<i32, Box<dyn Error>>`, with the sum of the amounts, or the first error. Each line
//      is checked against the whole `stock`. If there are no lines, the error is the text "nothing
//      ordered".
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   Ok(3)
//   Error: bad number: invalid digit found in string
//   Error: can't read: tea
//   Error: nothing ordered
//
// `rbe` also runs the tests at the bottom of this file.

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

fn main() {
    println!("{:?}", order("tea x 3", 5));
    for lines in [&["tea x 3", "cake x two"][..], &["tea"], &[]] {
        match total(lines, 5) {
            Ok(n) => println!("{n}"),
            Err(e) => println!("Error: {e}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert!(matches!(order("tea x 3", 5), Ok(3)));
        assert!(matches!(order("tea x 9", 5), Err(OrderError::SoldOut)));
        assert!(matches!(
            order("tea x two", 5),
            Err(OrderError::BadNumber(_))
        ));
        let text = |r: Result<i32, Box<dyn Error>>| r.map_err(|e| e.to_string());
        assert_eq!(text(total(&["tea x 3", "cake x 1"], 5)), Ok(4));
        assert_eq!(
            text(total(&["tea"], 5)),
            Err(String::from("can't read: tea"))
        );
        assert_eq!(
            text(total(&["a x b"], 5)),
            Err(String::from("bad number: invalid digit found in string"))
        );
        assert_eq!(text(total(&[], 5)), Err(String::from("nothing ordered")));
    }
}
