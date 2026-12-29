// Practises: `TryFrom` for conversions that can fail, and `try_into` on the other side.
// RBE: Conversion → TryFrom and TryInto

#[derive(Debug, PartialEq)]
struct Percent(u8);

impl TryFrom<i32> for Percent {
    type Error = String;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        // TODO: accept 0 to 100 inclusive. Otherwise return
        // Err(format!("{value} is not a percentage")).
        todo!()
    }
}

// The standard library implements `TryFrom` between all the integer types.
fn to_byte(n: i64) -> Option<u8> {
    // TODO: use `u8::try_from(n)` and turn the `Result` into an `Option` with `.ok()`.
    todo!()
}

fn half_of(n: i32) -> Result<Percent, String> {
    // TODO: convert `n / 2` with `.try_into()`. The return type tells it what to convert into.
    todo!()
}

fn main() {
    println!(
        "{:?} {:?} {:?}",
        Percent::try_from(42),
        to_byte(300),
        half_of(150).map(|p| p.0)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent() {
        assert_eq!(Percent::try_from(0), Ok(Percent(0)));
        assert_eq!(Percent::try_from(100), Ok(Percent(100)));
        assert_eq!(
            Percent::try_from(101),
            Err("101 is not a percentage".to_string())
        );
        assert_eq!(
            Percent::try_from(-1),
            Err("-1 is not a percentage".to_string())
        );
    }

    #[test]
    fn bytes() {
        assert_eq!(to_byte(255), Some(255));
        assert_eq!(to_byte(256), None);
        assert_eq!(to_byte(-1), None);
    }

    #[test]
    fn halves() {
        assert_eq!(half_of(150), Ok(Percent(75)));
        assert!(half_of(300).is_err());
    }
}
