// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/4_ownership/not_just_a_name.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        let text = String::from("Tea");
        let place = format!("{:p}", &text);
        assert_eq!(
            variable_at(&text) == place,
            true,
            "variable_at(&text) == the variable address of text"
        );
        let place = format!("{:p}", text.as_ptr());
        assert_eq!(
            letters_at(&text) == place,
            true,
            "letters_at(&text) == the data address of text"
        );
    }
}
