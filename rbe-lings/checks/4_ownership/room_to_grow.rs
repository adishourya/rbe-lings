// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/4_ownership/room_to_grow.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        let mut text = String::with_capacity(5);
        text.push_str("Tea");
        assert_eq!(
            fits(&text, &String::from("!!")),
            true,
            "fits, with 2 letters for 2 free places,"
        );
        assert_eq!(
            fits(&text, &String::from("!!!")),
            false,
            "fits, with 3 letters for 2 free places,"
        );
        assert_eq!(
            add(&mut text, &String::from("!!")),
            true,
            "add, with enough room,"
        );
        assert_eq!(text, "Tea!!", "the text after add");
        let before = format!("{:p}", text.as_ptr());
        let stayed = add(&mut text, &"!".repeat(5_000_000));
        let really = before == format!("{:p}", text.as_ptr());
        assert_eq!(stayed, really, "add, with five million letters more,");
        assert_eq!(text.len(), 5_000_005, "the length after that");
    }
}
