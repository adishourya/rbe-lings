// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/7_collections/to_do_list.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        let mut t = Todo::new();
        assert_eq!(t.next(), None, "next() of an empty list");
        t.add("a");
        t.add("b");
        t.add("a");
        assert_eq!(t.items.len(), 2, "how many after adding a, b, a");
        t.urgent("c");
        assert_eq!(t.next(), Some(String::from("c")), "next() after urgent(\"c\")");
        assert_eq!(t.next(), Some(String::from("a")), "the next() after that");
    }
}
