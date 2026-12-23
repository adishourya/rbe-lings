// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/6_enums/open_it.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        assert_eq!(greeting(Some("Ben")), "Hello, Ben!", "greeting(Some(\"Ben\"))");
        assert_eq!(greeting(None), "Hello, whoever you are!", "greeting(None)");
        assert_eq!(to_pay(1200, Some(500)), 700, "to_pay(1200, Some(500))");
        assert_eq!(to_pay(1200, None), 1200, "to_pay(1200, None)");
        assert_eq!(both(Some(1), Some(2)), Some(3), "both(Some(1), Some(2))");
        assert_eq!(both(None, Some(2)), None, "both(None, Some(2))");
    }
}
