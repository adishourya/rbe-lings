// GOAL
//   Make an enum whose variants carry different data: three ways to send a delivery.
//
// DO
//   1. Make the enum `Delivery` with three variants: `Pickup`, `Bike(i32)` with the distance in
//      km, and `Parcel { grams: i32, express: bool }`.
//   2. Write the method `cents(&self)`, which gives back the price as an i32.
//   3. `Pickup` is free. `Bike` costs 100 a km, but at least 300.
//   4. `Parcel` costs 500 up to and including 2000 grams, and 900 above that. If it's express,
//      that's 700 more.
//
// RULES
//   - Leave `main` as it is.
//
// PRINTS, when it's right
//   0
//   500
//   1600
//
// `rbe` also calls your functions with other values than `main` does.

fn main() {
    println!("{}", Delivery::Pickup.cents());
    println!("{}", Delivery::Bike(5).cents());
    println!(
        "{}",
        Delivery::Parcel {
            grams: 2500,
            express: true
        }
        .cents()
    );
}
