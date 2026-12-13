// Practises: iterating over `Result`s: skip the failures, fail the whole thing, or keep both.
// RBE: Error handling → Iterating over Results

use std::num::ParseIntError;

// Ignore what doesn't parse: `ok()` turns each `Result` into an `Option`, and `filter_map`
// keeps only the `Some`s.
fn parse_valid(strings: &[&str]) -> Vec<i32> {
    strings
        .iter()
        .filter_map(|s| s.parse::<i32>().ok())
        .collect()
}

// `Result` implements `FromIterator`: collecting `Result<i32, E>`s into a `Result<Vec<i32>, E>`
// stops at the first `Err` and returns it.
fn parse_all(strings: &[&str]) -> Result<Vec<i32>, ParseIntError> {
    strings.iter().map(|s| s.parse::<i32>()).collect()
}

// Keep both sides: `partition` splits by a predicate, then unwrap each half.
fn split_results(strings: &[&str]) -> (Vec<i32>, Vec<ParseIntError>) {
    let (numbers, errors): (Vec<_>, Vec<_>) = strings
        .iter()
        .map(|s| s.parse::<i32>())
        .partition(Result::is_ok);
    let numbers = numbers.into_iter().map(Result::unwrap).collect();
    let errors = errors.into_iter().map(Result::unwrap_err).collect();
    (numbers, errors)
}

fn main() {
    let strings = ["42", "tofu", "93", "999", "18"];
    println!("{:?}", parse_valid(&strings));
    println!("{:?}", parse_all(&strings));
    println!("{:?}", split_results(&strings));
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIXED: [&str; 5] = ["42", "tofu", "93", "", "18"];

    #[test]
    fn skips_failures() {
        assert_eq!(parse_valid(&MIXED), [42, 93, 18]);
    }

    #[test]
    fn fails_whole() {
        assert_eq!(parse_all(&["1", "2"]), Ok(vec![1, 2]));
        assert_eq!(
            parse_all(&MIXED).unwrap_err().to_string(),
            "invalid digit found in string"
        );
    }

    #[test]
    fn keeps_both() {
        let (numbers, errors) = split_results(&MIXED);
        assert_eq!(numbers, [42, 93, 18]);
        let messages: Vec<String> = errors.iter().map(|e| e.to_string()).collect();
        assert_eq!(
            messages,
            [
                "invalid digit found in string",
                "cannot parse integer from empty string"
            ]
        );
    }
}
