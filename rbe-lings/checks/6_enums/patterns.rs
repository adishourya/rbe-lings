// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/6_enums/patterns.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        assert_eq!(grade(100), "A", "grade(100)");
        assert_eq!(grade(89), "B", "grade(89)");
        assert_eq!(grade(50), "C", "grade(50)");
        assert_eq!(grade(49), "F", "grade(49)");
        assert_eq!(grade(-1), "not possible", "grade(-1)");
        assert_eq!(fizz(15), "fizzbuzz", "fizz(15)");
        assert_eq!(fizz(9), "fizz", "fizz(9)");
        assert_eq!(fizz(10), "buzz", "fizz(10)");
        assert_eq!(fizz(7), "7", "fizz(7)");
    }
}
