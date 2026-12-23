// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/7_collections/words.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        assert_eq!(initials("Ada Lovelace"), "AL", "initials(\"Ada Lovelace\")");
        assert_eq!(initials("  Émile   Zola "), "ÉZ", "initials(\"  Émile   Zola \")");
        assert_eq!(count_vowels("Apple pie"), 4, "count_vowels(\"Apple pie\")");
        assert_eq!(parse_line("Tea:  green "), Some(("Tea", "green")), "parse_line(\"Tea:  green \")");
        assert_eq!(parse_line("Tea"), None, "parse_line(\"Tea\")");
    }
}
