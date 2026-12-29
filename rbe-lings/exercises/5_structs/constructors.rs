// GOAL
//   Make a type that can be built in several ways.
//
// DO
//   1. Write an `impl Time` block with the four functions below.
//   2. `Time::new(hours, minutes)` gives back a Time. `minutes` may be 60 or more, and then
//      becomes hours: Time::new(1, 75) is 2 hours 15.
//   3. `Time::from_minutes(minutes)` gives back a Time: Time::from_minutes(135) is 2 hours 15.
//   4. `Time::midnight()` gives back 0 hours 0.
//   5. `show()` is a method. It gives back a String like "02:15", with two digits each.
//
// RULES
//   - All numbers are i32. In a finished Time, `minutes` is always below 60.
//   - Leave the struct and `main` as they are.
//   - Try to have the calculation in one place only. (`rbe` doesn't check this one.)
//
// PRINTS, when it's right
//   02:15
//   02:15
//   Time { hours: 0, minutes: 0 }
//
// `rbe` also calls your functions with other values than `main` does.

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
