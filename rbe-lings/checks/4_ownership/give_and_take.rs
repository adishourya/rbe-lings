// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/4_ownership/give_and_take.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        let signed = sign(String::from("Hi"), String::from("Eve"));
        assert_eq!(signed, "Hi\nYours, Eve", "sign(\"Hi\", \"Eve\")");
        let (text, n) = length(String::from("tea"));
        assert_eq!(text, "tea", "the text from length(\"tea\")");
        assert_eq!(n, 3, "the number from length(\"tea\")");
    }
}
