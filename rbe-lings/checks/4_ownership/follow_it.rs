// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/4_ownership/follow_it.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        let mut bill = 1250;
        add_tip(&mut bill, &100);
        assert_eq!(bill, 1350, "bill, after add_tip(&mut bill, &100),");
        assert_eq!(is_free(&0), true, "is_free(&0)");
        assert_eq!(is_free(&5), false, "is_free(&5)");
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
    }
}
