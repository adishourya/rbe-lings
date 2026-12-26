// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/4_ownership/point_elsewhere.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        let (mut from, mut to) = (70, 5);
        move_all(&mut from, &mut to);
        assert_eq!(from, 0, "from, after move_all");
        assert_eq!(to, 75, "to, after move_all");
        let mut order = String::from("Tea");
        change_order(&mut order);
        assert_eq!(order, "Water", "order, after change_order");
    }
}
