// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/4_ownership/views.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        assert_eq!(year("1999-07-01"), "1999", "year(\"1999-07-01\")");
        assert_eq!(month("1999-07-01"), "07", "month(\"1999-07-01\")");
        assert_eq!(is_december("1999-07-01"), false, "is_december(\"1999-07-01\")");
        assert_eq!(is_december("2026-12-24"), true, "is_december(\"2026-12-24\")");
        assert_eq!(highest(&[3, 9, 4]), 9, "highest(&[3, 9, 4])");
        assert_eq!(highest(&[-5, -2]), -2, "highest(&[-5, -2])");
    }
}
