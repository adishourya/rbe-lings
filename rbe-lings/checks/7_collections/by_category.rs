// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/7_collections/by_category.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        let t = totals(&[("food", 350), ("travel", 280), ("food", 405)]);
        assert_eq!(t.get("food"), Some(&755), "the total for food");
        assert_eq!(t.len(), 2, "how many categories");
        assert_eq!(most(&t), Some(String::from("food")), "most(...)");
        assert_eq!(most(&totals(&[("b", 5), ("a", 5), ("c", 1)])), Some(String::from("a")), "most(...) when a and b have the same");
        assert_eq!(most(&HashMap::new()), None, "most(...) of nothing");
    }
}
