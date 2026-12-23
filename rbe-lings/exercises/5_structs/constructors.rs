// TODO: give `Time` three functions of the type and one method.
// - `Time::new(hours, minutes)`: minutes may be 60 or more. Time::new(1, 75) is 2 hours 15.
// - `Time::from_minutes(minutes)`: Time::from_minutes(135) is 2 hours 15.
// - `Time::midnight()`
// - `show()`: a String like "02:15"
// Try to have the calculation in one place only.

#[derive(Debug)]
struct Time {
    hours: i32,
    minutes: i32,
}

fn main() {
    println!("{}", Time::new(1, 75).show());
    println!("{}", Time::from_minutes(135).show());
    println!("{:?}", Time::midnight());
}
