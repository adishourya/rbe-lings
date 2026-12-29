#[derive(Debug, PartialEq)]
struct Percent(u8);

impl TryFrom<i32> for Percent {
    type Error = String;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        // Once we know the value is in range, the `as u8` cast can't lose anything.
        if (0..=100).contains(&value) {
            Ok(Percent(value as u8))
        } else {
            Err(format!("{value} is not a percentage"))
        }
    }
}

fn to_byte(n: i64) -> Option<u8> {
    // Unlike `n as u8`, which would silently wrap 300 to 44, `try_from` refuses.
    u8::try_from(n).ok()
}

fn half_of(n: i32) -> Result<Percent, String> {
    // `TryInto<Percent> for i32` comes for free with our `TryFrom<i32> for Percent`.
    (n / 2).try_into()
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
