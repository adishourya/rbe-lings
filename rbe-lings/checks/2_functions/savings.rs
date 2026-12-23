// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/2_functions/savings.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        assert_eq!(sum_to(1), 1, "sum_to(1)");
        assert_eq!(sum_to(10), 55, "sum_to(10)");
        assert_eq!(savings(3), 600, "savings(3)");
        assert_eq!(savings(52), 137800, "savings(52)");
    }
}
