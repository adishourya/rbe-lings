// Practises: reading tests as a specification: `#[should_panic(expected = ...)]`, tests that
// return `Result<(), String>` and use `?`, and `#[ignore]`d tests.
// RBE: Testing → Unit testing (Tests and `?`, Testing panics, Ignoring tests)
//
// TODO: the tests are right, and the code under test has three bugs. Fix the code, not the
// tests. Run the tests and read each failure carefully: a `?` in a test turns an `Err` into
// a failure that prints the error.

pub fn divide_non_zero_result(a: u32, b: u32) -> u32 {
    if b == 0 {
        panic!("Cannot divide by zero");
    } else if a < b {
        panic!("Divide result is zero");
    }
    a / b
}

pub fn sqrt(number: f64) -> Result<f64, String> {
    if number > 0.0 {
        Ok(number.powf(0.5))
    } else {
        Err("negative floats don't have square roots".to_owned())
    }
}

// "width = 3" -> ("width", 3). Spaces around the key and value don't matter.
pub fn parse_setting(line: &str) -> Result<(String, u32), String> {
    let (key, value) = line
        .split_once(':')
        .ok_or(format!("missing '=' in {line:?}"))?;
    let value = value
        .trim()
        .parse::<u32>()
        .map_err(|e| format!("bad value in {line:?}: {e}"))?;
    Ok((key.trim().to_string(), value))
}

fn main() {
    println!("10 / 2 = {}", divide_non_zero_result(10, 2));
    println!("sqrt(2) = {:?}", sqrt(2.0));
    println!("{:?}", parse_setting("width = 3"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_divide() {
        assert_eq!(divide_non_zero_result(10, 2), 5);
    }

    #[test]
    #[should_panic(expected = "Divide-by-zero error")]
    fn test_divide_by_zero() {
        divide_non_zero_result(1, 0);
    }

    #[test]
    #[should_panic(expected = "Divide result is zero")]
    fn test_zero_result() {
        divide_non_zero_result(1, 10);
    }

    #[test]
    fn test_sqrt() -> Result<(), String> {
        let x = 4.0;
        assert_eq!(sqrt(x)?.powf(2.0), x);
        assert_eq!(sqrt(0.0)?, 0.0);
        assert!(sqrt(-1.0).is_err());
        Ok(())
    }

    #[test]
    fn test_settings() -> Result<(), String> {
        assert_eq!(parse_setting("width = 3")?, ("width".to_string(), 3));
        assert_eq!(parse_setting("depth=10")?, ("depth".to_string(), 10));
        assert!(parse_setting("width 3").is_err());
        assert!(parse_setting("width = three").is_err());
        Ok(())
    }

    // Slow, so `cargo test` skips it; run it with `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn test_sqrt_sweep() {
        for i in 0..10_000_000u32 {
            let x = f64::from(i);
            assert!((sqrt(x).unwrap().powi(2) - x).abs() <= x * 1e-12);
        }
    }
}
