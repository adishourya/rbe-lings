// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/4_ownership/same_or_equal.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        let (a, b, c) = (
            String::from("jam"),
            String::from("jam"),
            String::from("cake"),
        );
        assert_eq!(equal(&a, &b), true, "equal, for two texts \"jam\",");
        assert_eq!(same(&a, &b), false, "same, for two texts \"jam\",");
        assert_eq!(same(&a, &a), true, "same, for one text twice,");
        assert_eq!(equal(&a, &c), false, "equal(\"jam\", \"cake\")");
        assert_eq!(same(&a, &c), false, "same(\"jam\", \"cake\")");
    }
}
