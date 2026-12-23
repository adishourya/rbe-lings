// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/9_libraries/write_tests.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        assert_eq!(discount(10000), 1000, "discount(10000)");
        assert_eq!(discount(500000), 2000, "discount(500000)");
        assert_eq!(discount(5000), 250, "discount(5000)");
        assert_eq!(discount(4999), 0, "discount(4999)");
    }
}
