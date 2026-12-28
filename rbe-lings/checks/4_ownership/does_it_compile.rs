// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/4_ownership/does_it_compile.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        assert_eq!(twice(), "Tea and Tea", "twice()");
        assert_eq!(two_changes(), "Tea!?", "two_changes()");
        assert_eq!(before_and_after(), "3 12", "before_and_after()");
        let names = (String::from("Emma"), String::from("Jo"));
        assert_eq!(first_length(&names), 4, "first_length, for Emma and Jo,");
        assert_eq!(first_two(), "Te", "first_two()");
        assert_eq!(new_owner(), "Tea, still Tea", "new_owner()");
    }
}
