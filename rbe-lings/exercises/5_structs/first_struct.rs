// GOAL
//   Make a struct, and functions that build, read and change one.
//
// DO
//   1. Make a struct `Trip` with three fields: `place` (String), `days` (i32) and `cents_per_day`
//      (i32).
//   2. Finish `trip(place, days, cents_per_day)`: give back a `Trip` with these values.
//   3. Write `cost(trip)`: it borrows a trip, and gives back what all days cost together, in cents
//      (i32).
//   4. Write `one_more_day(trip)`: it borrows a trip to change it, and makes it one day longer. It
//      gives nothing back.
//
// RULES
//   - Leave `main` as it is.
//
// PRINTS, when it's right
//   Rome: 4 days, 36000 cents
//
// `rbe` also calls your functions with other values than `main` does.

fn trip(place: &str, days: i32, cents_per_day: i32) -> Trip {}

fn main() {
    let mut rome = trip("Rome", 3, 9000);
    one_more_day(&mut rome);
    println!("{}: {} days, {} cents", rome.place, rome.days, cost(&rome));
}
