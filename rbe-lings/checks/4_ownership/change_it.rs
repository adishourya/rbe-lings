// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/4_ownership/change_it.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        let mut log = String::from("Tea: 350\n");
        let mut total = 350;
        add(&mut log, &mut total, &String::from("Jam"), 220);
        assert_eq!(log, "Tea: 350\nJam: 220\n", "the log after add(..., \"Jam\", 220)");
        assert_eq!(total, 570, "the total after add(..., \"Jam\", 220)");
    }
}
