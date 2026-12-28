// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/4_ownership/part_sizes.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        assert_eq!(text_view("tea"), (16, 3), "text_view(\"tea\")");
        assert_eq!(text_view("Café"), (16, 5), "text_view(\"Café\")");
        assert_eq!(number_view(&[1, 2, 3]), (16, 12), "number_view(&[1, 2, 3])");
    }
}
