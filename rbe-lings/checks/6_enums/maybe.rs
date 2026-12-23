// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/6_enums/maybe.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        assert_eq!(highest(&[]), None, "highest(&[])");
        assert_eq!(highest(&[3, 9, 4]), Some(9), "highest(&[3, 9, 4])");
        assert_eq!(divide(9, 2), Some(4), "divide(9, 2)");
        assert_eq!(divide(9, 0), None, "divide(9, 0)");
        assert_eq!(price("cake"), Some(405), "price(\"cake\")");
        assert_eq!(price("soup"), None, "price(\"soup\")");
    }
}
