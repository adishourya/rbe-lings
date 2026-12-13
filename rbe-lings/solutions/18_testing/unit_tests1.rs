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
    println!(
        "2 + 2 = {}; 2024 is a leap year: {}",
        add(2, 2),
        is_leap_year(2024)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        // `assert_eq!` prints both sides when it fails, so a plain call is already informative.
        assert_eq!(add(1, 2), 3);
        assert_eq!(add(-4, 4), 0);
    }

    #[test]
    fn test_leap_years() {
        for year in [2024, 2000] {
            assert!(is_leap_year(year), "{year} should be a leap year");
        }
        // `assert!` only sees a bool, so without a message a failure says nothing about which
        // year broke.
        for year in [1900, 2023] {
            assert!(!is_leap_year(year), "{year} should not be a leap year");
        }
    }

    #[test]
    fn test_fizzbuzz() {
        assert_eq!(fizzbuzz(15), "FizzBuzz", "multiples of 15 are FizzBuzz");
        assert_eq!(fizzbuzz(9), "Fizz", "multiples of 3 are Fizz");
        assert_ne!(fizzbuzz(7), "Fizz", "7 is not a multiple of 3");
    }
}
