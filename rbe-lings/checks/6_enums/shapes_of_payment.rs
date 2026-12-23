// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/6_enums/shapes_of_payment.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        assert_eq!(Delivery::Pickup.cents(), 0, "Pickup");
        assert_eq!(Delivery::Bike(1).cents(), 300, "Bike(1)");
        assert_eq!(Delivery::Bike(5).cents(), 500, "Bike(5)");
        assert_eq!(Delivery::Parcel { grams: 2000, express: false }.cents(), 500, "a parcel of 2000 grams");
        assert_eq!(Delivery::Parcel { grams: 2001, express: true }.cents(), 1600, "an express parcel of 2001 grams");
    }
}
