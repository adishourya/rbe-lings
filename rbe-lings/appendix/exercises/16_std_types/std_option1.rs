// Practises: `Option<T>` for a function that can fail: return `Some(value)` or `None`, and
// handle both with `match`. `unwrap` on `None` panics.
// RBE: Std library types → Option
//
// Fill in the `todo!()`s. Don't use `i32::checked_div`: write the check yourself.

// `None` if `divisor` is 0, otherwise `Some(dividend / divisor)`.
fn checked_division(dividend: i32, divisor: i32) -> Option<i32> {
    todo!()
}

// "7 / 2 = 3", or "7 / 0 failed!" (use `match` on `checked_division`).
fn try_division(dividend: i32, divisor: i32) -> String {
    todo!()
}

// TODO: the index of the first negative number, if there is one.
fn first_negative(xs: &[i32]) -> Option<usize> {
    todo!()
}

fn main() {
    println!("{}", try_division(4, 2));
    println!("{}", try_division(1, 0));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn division() {
        assert_eq!(checked_division(7, 2), Some(3));
        assert_eq!(checked_division(7, 0), None);
        assert_eq!(try_division(7, 2), "7 / 2 = 3");
        assert_eq!(try_division(7, 0), "7 / 0 failed!");
    }

    #[test]
    fn negatives() {
        assert_eq!(first_negative(&[3, 0, -1, -5]), Some(2));
        assert_eq!(first_negative(&[1, 2]), None);
    }

    #[test]
    #[should_panic]
    fn unwrapping_none_panics() {
        checked_division(1, 0).unwrap();
    }
}
