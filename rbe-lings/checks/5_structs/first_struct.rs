// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/5_structs/first_struct.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        let mut oslo = trip("Oslo", 2, 12000);
        assert_eq!(oslo.place, "Oslo", "the place of trip(\"Oslo\", 2, 12000)");
        assert_eq!(cost(&oslo), 24000, "cost of trip(\"Oslo\", 2, 12000)");
        one_more_day(&mut oslo);
        assert_eq!(oslo.days, 3, "the days after one_more_day");
    }
}
