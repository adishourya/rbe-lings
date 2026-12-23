// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/2_functions/price_doubles.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        assert_eq!(years_until(1000, 1000), 0, "years_until(1000, 1000)");
        assert_eq!(years_until(1000, 1030), 1, "years_until(1000, 1030)");
        assert_eq!(years_until(1000, 1100), 4, "years_until(1000, 1100)");
        assert_eq!(next_multiple(10, 4), 12, "next_multiple(10, 4)");
        assert_eq!(next_multiple(12, 4), 16, "next_multiple(12, 4)");
        assert_eq!(next_multiple(0, 7), 7, "next_multiple(0, 7)");
    }
}
