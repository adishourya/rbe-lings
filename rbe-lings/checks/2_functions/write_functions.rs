// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/2_functions/write_functions.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        assert_eq!(minutes(2, 15), 135, "minutes(2, 15)");
        assert_eq!(minutes(0, 5), 5, "minutes(0, 5)");
        assert_eq!(celsius(212.0), 100.0, "celsius(212.0)");
        assert_eq!(celsius(32.0), 0.0, "celsius(32.0)");
        assert_eq!(change(2000, 1250), 750, "change(2000, 1250)");
    }
}
