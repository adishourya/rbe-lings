use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum OrderError {
    BadLine(String),
    BadNumber(ParseIntError),
    SoldOut,
}

impl fmt::Display for OrderError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            OrderError::BadLine(line) => write!(f, "can't read: {line}"),
            OrderError::BadNumber(e) => write!(f, "bad number: {e}"),
            OrderError::SoldOut => write!(f, "sold out"),
        }
    }
}

impl Error for OrderError {}

impl From<ParseIntError> for OrderError {
    fn from(e: ParseIntError) -> Self {
        OrderError::BadNumber(e)
    }
}

fn order(line: &str, stock: i32) -> Result<i32, OrderError> {
    let Some((_, amount)) = line.split_once(" x ") else {
        return Err(OrderError::BadLine(line.to_string()));
    };
    let amount = amount.parse()?;
    if amount > stock {
        return Err(OrderError::SoldOut);
    }
    Ok(amount)
}

fn total(lines: &[&str], stock: i32) -> Result<i32, Box<dyn Error>> {
    if lines.is_empty() {
        return Err("nothing ordered".into());
    }
    let mut sum = 0;
    for line in lines {
        sum += order(line, stock)?;
    }
    Ok(sum)
}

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
