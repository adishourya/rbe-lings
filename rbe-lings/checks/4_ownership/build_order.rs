// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/4_ownership/build_order.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        assert_eq!(order(2, 1), "2 x tea, 1 x cake", "order(2, 1)");
        assert_eq!(order(3, 0), "3 x tea", "order(3, 0)");
        assert_eq!(stars(3), "***", "stars(3)");
        assert_eq!(stars(0), "", "stars(0)");
    }
}
