use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

// TODO:
// - `OrderError`: `BadLine(String)`, `BadNumber(ParseIntError)` and `SoldOut`, with Display:
//   "can't read: tea" / "bad number: " with the inner error / "sold out"
// - make it an `Error`, and give it `From<ParseIntError>`
// - `order(line, stock)`: "tea x 3" gives 3, if there's enough in stock. Use `?` for parsing.
// - `total(lines, stock)`: adds up the amounts of several lines. Any error will do: Box<dyn
//   Error>. If there are no lines, the error is the text "nothing ordered".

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
