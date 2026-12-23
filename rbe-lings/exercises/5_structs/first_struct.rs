// TODO: make a struct `Trip` with a place (String), days (i32), and cents_per_day (i32).
// Then finish the functions.
// - `trip(place, days, cents_per_day)` makes one.
// - `cost(trip)` borrows a trip, and gives back what it costs in all.
// - `one_more_day(trip)` makes a trip one day longer.

fn trip(place: &str, days: i32, cents_per_day: i32) -> Trip {}

fn main() {
    let mut rome = trip("Rome", 3, 9000);
    one_more_day(&mut rome);
    println!("{}: {} days, {} cents", rome.place, rome.days, cost(&rome));
}
