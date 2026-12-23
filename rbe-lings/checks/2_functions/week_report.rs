// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/2_functions/week_report.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        let week = [350, 0, 1200, 480, 2350, 999, 0];
        assert_eq!(total(week), 5379, "total([350, 0, 1200, 480, 2350, 999, 0])");
        assert_eq!(most(week), (2350, 4), "most([350, 0, 1200, 480, 2350, 999, 0])");
        assert_eq!(most([9, 1, 1, 1, 1, 1, 1]), (9, 0), "most([9, 1, 1, 1, 1, 1, 1])");
        assert_eq!(days_over(week, 500), 3, "days_over(week, 500)");
        assert_eq!(days_over(week, 1200), 1, "days_over(week, 1200)");
    }
}
