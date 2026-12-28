// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/4_ownership/inside_the_text.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        let date = String::from("1999-07-01");
        assert_eq!(
            starts_at(&date, &date[8..]),
            8,
            "starts_at(&date, &date[8..])"
        );
        assert_eq!(starts_at(&date, &date), 0, "starts_at(&date, &date)");
        assert_eq!(
            is_inside(&date, &date[8..]),
            true,
            "is_inside(&date, &date[8..])"
        );
        assert_eq!(
            is_inside(&date[0..4], &date[2..6]),
            false,
            "is_inside(&date[0..4], &date[2..6])"
        );
        assert_eq!(
            is_inside(&date[5..], &date[0..4]),
            false,
            "is_inside(&date[5..], &date[0..4])"
        );
        let copy = String::from(&date[8..]);
        assert_eq!(
            is_inside(&date, &copy),
            false,
            "is_inside, for a copy of the day,"
        );
    }
}
