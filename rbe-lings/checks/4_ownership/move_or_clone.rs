// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/4_ownership/move_or_clone.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        let jam = String::from("Jam");
        let first = evidence(&jam);
        let right = (format!("{:p}", &jam), format!("{:p}", jam.as_ptr()));
        assert_eq!(
            first == right,
            true,
            "evidence(&jam) == both addresses of jam"
        );
        let same = what_happened(&first, &evidence(&jam));
        assert_eq!(same, "nothing", "what_happened, with nothing in between,");
        let copy = jam.clone();
        let cloned = what_happened(&first, &evidence(&copy));
        assert_eq!(cloned, "cloned", "what_happened, after a clone,");
        let mine = jam;
        let moved = what_happened(&first, &evidence(&mine));
        assert_eq!(moved, "moved", "what_happened, after a move,");
    }
}
