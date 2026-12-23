// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/5_structs/constructors.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        assert_eq!(Time::new(1, 75).show(), "02:15", "Time::new(1, 75).show()");
        assert_eq!(Time::new(9, 5).show(), "09:05", "Time::new(9, 5).show()");
        assert_eq!(Time::from_minutes(59).show(), "00:59", "Time::from_minutes(59).show()");
        assert_eq!(Time::midnight().show(), "00:00", "Time::midnight().show()");
    }
}
