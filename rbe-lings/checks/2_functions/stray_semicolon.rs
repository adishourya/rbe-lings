// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/2_functions/stray_semicolon.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        assert_eq!(double(350), 700, "double(350)");
        assert_eq!(after_discount(1000, 15), 850, "after_discount(1000, 15)");
        assert_eq!(after_discount(200, 50), 100, "after_discount(200, 50)");
        assert_eq!(to_cents(12), 1200, "to_cents(12)");
    }
}
