// Practises: writing unit tests: a `#[cfg(test)] mod tests` with `use super::*;`, `#[test]`
// functions, and `assert!`, `assert_eq!` and `assert_ne!`, with custom failure messages.
// RBE: Testing → Unit testing
//
// The code under test is correct. Write the three test bodies (replace each `todo!()`).
// Custom messages work like `println!`: `assert!(cond, "year {} ...", year)`.

pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

pub fn is_leap_year(year: u32) -> bool {
    (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400)
}

pub fn fizzbuzz(n: u32) -> String {
    match (n % 3, n % 5) {
        (0, 0) => "FizzBuzz".to_string(),
        (0, _) => "Fizz".to_string(),
        (_, 0) => "Buzz".to_string(),
        _ => n.to_string(),
    }
}

fn main() {
    let line: Vec<String> = (1..=15).map(fizzbuzz).collect();
    println!("{}", line.join(" "));
    println!("2 + 2 = {}; 2024 is a leap year: {}", add(2, 2), is_leap_year(2024));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        // TODO: `assert_eq!` that add(1, 2) is 3 and add(-4, 4) is 0.
        todo!()
    }

    #[test]
    fn test_leap_years() {
        // TODO: `assert!` that 2024 and 2000 are leap years. Then `assert!` that 1900 and 2023
        // are NOT, with a message that names the year if it fails.
        todo!()
    }

    #[test]
    fn test_fizzbuzz() {
        // TODO: `assert_eq!` that fizzbuzz(15) is "FizzBuzz" and fizzbuzz(9) is "Fizz", and
        // `assert_ne!` that fizzbuzz(7) is not "Fizz". Give each one a custom message.
        todo!()
    }
}
