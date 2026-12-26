// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/4_ownership/star_or_not.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        let mut bill = 1250;
        add_tip(&mut bill, &100);
        assert_eq!(bill, 1350, "bill, after add_tip(&mut bill, &100),");
        clear(&mut bill);
        assert_eq!(bill, 0, "bill, after clear");
        assert_eq!(is_free(&0), true, "is_free(&0)");
        assert_eq!(is_free(&5), false, "is_free(&5)");
        assert_eq!(same_price(&3, &3), true, "same_price(&3, &3)");
        assert_eq!(same_price(&3, &4), false, "same_price(&3, &4)");
        assert_eq!(first_price(&(7, 8)), 7, "first_price(&(7, 8))");
    }
}
