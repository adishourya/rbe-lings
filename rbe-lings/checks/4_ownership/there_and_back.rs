// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/4_ownership/there_and_back.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        let jam = String::from("Jam");
        let letters = format!("{:p}", jam.as_ptr());
        let variable = format!("{:p}", &jam);
        let (back, variable_inside, letters_inside) = visit(jam);
        assert_eq!(back, "Jam", "the text from visit(\"Jam\")");
        assert_eq!(
            letters_inside == letters,
            true,
            "is the data address in visit the same as before?"
        );
        assert_eq!(
            letters_inside == format!("{:p}", back.as_ptr()),
            true,
            "is the data address in visit the same as afterwards?"
        );
        assert_eq!(
            &variable_inside[0..2],
            "0x",
            "how the variable address begins"
        );
        assert_eq!(
            variable_inside == variable,
            false,
            "is the variable address in visit the same as before?"
        );
    }
}
