// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/4_ownership/measure_it.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        let roomy = String::with_capacity(50);
        assert_eq!(variable(&roomy), 24, "variable(&roomy)");
        assert_eq!(variable(&String::from("Tea")), 24, "variable(\"Tea\")");
        assert_eq!(
            on_heap(&roomy),
            50,
            "on_heap of an empty text with a capacity of 50"
        );
        assert_eq!(on_heap(&String::from("Tea")), 3, "on_heap(\"Tea\")");
    }
}
