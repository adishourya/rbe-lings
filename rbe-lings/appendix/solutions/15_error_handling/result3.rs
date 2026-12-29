// Practises: type aliases for `Result`, generic over the success type.
// RBE: Error handling → Result → aliases for Result

use std::num::ParseIntError;

// The error type is fixed; `T` is left open, so one alias serves every function in the module.
type AliasedResult<T> = Result<T, ParseIntError>;

fn multiply(a: &str, b: &str) -> AliasedResult<i32> {
    a.parse::<i32>()
        .and_then(|a| b.parse::<i32>().map(|b| a * b))
}

fn parse_byte(s: &str) -> AliasedResult<u8> {
    s.parse::<u8>()
}

fn main() {
    println!("{:?}", multiply("10", "2"));
    println!("{:?}", parse_byte("300"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn works() {
        assert_eq!(multiply("10", "2"), Ok(20));
        assert_eq!(parse_byte("255"), Ok(255));
        assert!(parse_byte("256").is_err());
    }
}
