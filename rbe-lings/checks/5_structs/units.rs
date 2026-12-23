// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/5_structs/units.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        assert_eq!(trip_minutes(Km(90), KmPerHour(120)), 45, "trip_minutes(Km(90), KmPerHour(120))");
        assert_eq!(trip_minutes(Km(10), KmPerHour(60)), 10, "trip_minutes(Km(10), KmPerHour(60))");
    }
}
