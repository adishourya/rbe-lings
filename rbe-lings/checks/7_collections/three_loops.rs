// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/7_collections/three_loops.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        let mut prices = vec![350, 400];
        assert_eq!(total(&prices), 750, "total(&[350, 400])");
        raise(&mut prices, 10);
        assert_eq!(prices, vec![385, 440], "[350, 400] after raise(10)");
        assert_eq!(numbered(&["tea", "cake"]), "1. tea\n2. cake\n", "numbered(&[\"tea\", \"cake\"])");
    }
}
