// Practises: mixing `Option` and `Result`: an `Option<Result<..>>`, and swapping it into a
// `Result<Option<..>>`.
// RBE: Error handling → Multiple error types → Pulling Results out of Options

use std::num::ParseIntError;

// Two things can go wrong: no first element (`None`), or it isn't a number (`Some(Err)`).
fn double_first(vec: &[&str]) -> Option<Result<i32, ParseIntError>> {
    // TODO: `None` for an empty slice; otherwise `Some` of the first item parsed and doubled.
    // `vec.first()` is an `Option`, and `parse` a `Result`: `map` both.
    todo!()
}

// Often an empty input is fine but a bad number should stop everything, so the `Result`
// belongs outside.
fn double_first_flipped(vec: &[&str]) -> Result<Option<i32>, ParseIntError> {
    // TODO: swap the layers of `double_first(vec)`: `None` -> `Ok(None)`,
    // `Some(Err(e))` -> `Err(e)`, `Some(Ok(v))` -> `Ok(Some(v))`.
    todo!()
}

fn main() {
    println!("{:?}", double_first(&["42", "93"]));
    println!("{:?}", double_first_flipped(&["tofu"]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn option_of_result() {
        assert_eq!(double_first(&["42", "93"]), Some(Ok(84)));
        assert_eq!(double_first(&[]), None);
        assert!(matches!(double_first(&["tofu"]), Some(Err(_))));
    }

    #[test]
    fn result_of_option() {
        assert_eq!(double_first_flipped(&["42"]), Ok(Some(84)));
        assert_eq!(double_first_flipped(&[]), Ok(None));
        assert!(double_first_flipped(&["tofu", "1"]).is_err());
    }
}
