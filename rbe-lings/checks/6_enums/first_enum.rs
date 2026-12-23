// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/6_enums/first_enum.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        assert_eq!(cents(Size::Small), 250, "cents(Size::Small)");
        assert_eq!(cents(bigger(Size::Small)), 300, "cents(bigger(Size::Small))");
        assert_eq!(cents(bigger(Size::Large)), 350, "cents(bigger(Size::Large))");
    }
}
