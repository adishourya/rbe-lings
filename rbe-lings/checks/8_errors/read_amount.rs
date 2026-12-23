// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/8_errors/read_amount.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        assert_eq!(cents(" 350 "), Ok(350), "cents(\" 350 \")");
        assert_eq!(cents("abc"), Err(String::from("\"abc\" isn't an amount")), "cents(\"abc\")");
        assert_eq!(add("1", "2"), Ok(3), "add(\"1\", \"2\")");
        assert_eq!(add("1", "x"), Err(String::from("\"x\" isn't an amount")), "add(\"1\", \"x\")");
        assert_eq!(to_u8(255), Some(255), "to_u8(255)");
        assert_eq!(to_u8(-1), None, "to_u8(-1)");
    }
}
