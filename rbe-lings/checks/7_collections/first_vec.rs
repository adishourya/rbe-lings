// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/7_collections/first_vec.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        assert_eq!(evens(9), vec![2, 4, 6, 8], "evens(9)");
        assert_eq!(evens(1), vec![], "evens(1)");
        assert_eq!(at(&[5, 6], 1), 6, "at(&[5, 6], 1)");
        assert_eq!(at(&[5, 6], 2), 0, "at(&[5, 6], 2)");
        assert_eq!(without_zeros(&[350, 0, 1200, 0]), vec![350, 1200], "without_zeros(&[350, 0, 1200, 0])");
    }
}
