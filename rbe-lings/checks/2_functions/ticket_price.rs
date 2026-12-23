// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/2_functions/ticket_price.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        assert_eq!(ticket(3), 0, "ticket(3)");
        assert_eq!(ticket(4), 600, "ticket(4)");
        assert_eq!(ticket(17), 600, "ticket(17)");
        assert_eq!(ticket(18), 1200, "ticket(18)");
        assert_eq!(ticket(64), 1200, "ticket(64)");
        assert_eq!(ticket(65), 800, "ticket(65)");
        assert_eq!(is_weekend(5), false, "is_weekend(5)");
        assert_eq!(is_weekend(6), true, "is_weekend(6)");
        assert_eq!(is_weekend(7), true, "is_weekend(7)");
    }
}
