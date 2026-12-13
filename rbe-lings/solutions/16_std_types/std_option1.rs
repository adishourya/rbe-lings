fn checked_division(dividend: i32, divisor: i32) -> Option<i32> {
    if divisor == 0 {
        // Failure is a value the caller has to deal with, not a crash.
        None
    } else {
        Some(dividend / divisor)
    }
}

fn try_division(dividend: i32, divisor: i32) -> String {
    match checked_division(dividend, divisor) {
        None => format!("{dividend} / {divisor} failed!"),
        Some(quotient) => format!("{dividend} / {divisor} = {quotient}"),
    }
}

fn first_negative(xs: &[i32]) -> Option<usize> {
    xs.iter().position(|&x| x < 0)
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
