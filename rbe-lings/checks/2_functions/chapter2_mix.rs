// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/2_functions/chapter2_mix.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        assert_eq!(repay(100000, 30000), (4, 102248), "repay(100000, 30000)");
        assert_eq!(repay(50, 100), (1, 50), "repay(50, 100)");
        assert_eq!(repay(100000, 1000), (0, 0), "repay(100000, 1000)");
        assert_eq!(repay(100000, 500), (0, 0), "repay(100000, 500)");
    }
}
