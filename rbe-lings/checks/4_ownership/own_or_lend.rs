// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/4_ownership/own_or_lend.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        assert_eq!(price_tag("Jam", 205), "Jam: 2.05", "price_tag(\"Jam\", 205)");
        assert_eq!(currency_amount("EUR 7.50"), "7.50", "currency_amount(\"EUR 7.50\")");
        assert_eq!(name_or_unknown(""), "unknown", "name_or_unknown(\"\")");
        assert_eq!(name_or_unknown("Ben"), "Ben", "name_or_unknown(\"Ben\")");
    }
}
