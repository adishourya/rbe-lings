// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/4_ownership/what_is_n.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        assert_eq!(total(&[3, 9, 4]), 16, "total(&[3, 9, 4])");
        assert_eq!(highest(&[3, 9, 4]), 9, "highest(&[3, 9, 4])");
        assert_eq!(highest(&[-5, -2]), -2, "highest(&[-5, -2])");
        assert_eq!(
            count_letters(&[String::from("ab"), String::from("c")]),
            3,
            "count_letters(&[String::from(\"ab\"), String::from(\"c\")])"
        );
    }
}
