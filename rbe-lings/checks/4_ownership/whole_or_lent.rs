// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/4_ownership/whole_or_lent.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        assert_eq!(is_tea("tea"), true, "is_tea(\"tea\")");
        assert_eq!(is_tea("jam"), false, "is_tea(\"jam\")");
        assert_eq!(
            same_day("2026-11-24", "1999-01-24"),
            true,
            "same_day(\"2026-11-24\", \"1999-01-24\")"
        );
        assert_eq!(
            same_day("2026-11-24", "2026-11-25"),
            false,
            "same_day(\"2026-11-24\", \"2026-11-25\")"
        );
        assert_eq!(
            month_and_day("1999-07-01"),
            "07-01",
            "month_and_day(\"1999-07-01\")"
        );
        assert_eq!(
            without_first(&[1, 2, 3]),
            [2, 3],
            "without_first(&[1, 2, 3])"
        );
        assert_eq!(last(&[4, 9]), 9, "last(&[4, 9])");
    }
}
