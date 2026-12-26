// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/4_ownership/take_it_out.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        let names = (String::from("Jo"), String::from("Max"));
        assert_eq!(first_name(&names), "Jo", "first_name(&names)");
        assert_eq!(letters(&names), 5, "letters(&names)");
        let mut log = String::from("tea");
        assert_eq!(empty(&mut log), "tea", "empty(&mut log)");
        assert_eq!(log, "", "the log afterwards");
    }
}
