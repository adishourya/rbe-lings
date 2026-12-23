// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/4_ownership/lend_it.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        let tea = String::from("tea");
        let cake = String::from("cake");
        assert_eq!(total_length(&tea, &cake), 7, "total_length(&tea, &cake)");
        assert_eq!(louder(&tea), "TEA!", "louder(&tea)");
    }
}
