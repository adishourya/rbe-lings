// GOAL
//   Let the compiler notice when two numbers are swapped. The program compiles now, but `main`
//   passes them in the wrong order.
//
// DO
//   1. Make two structs, `Km(i32)` and `KmPerHour(i32)`.
//   2. Change `trip_minutes`: `distance` is a `Km` and `speed` a `KmPerHour`. It still gives back
//      an i32, with the same calculation.
//   3. In `main`, call it for 90 km at 120 km an hour, with both new types.
//
// RULES
//   - Change nothing else.
//
// PRINTS, when it's right
//   45 minutes
//
// `rbe` also calls your functions with other values than `main` does.

fn trip_minutes(distance: i32, speed: i32) -> i32 {
    distance * 60 / speed
}

fn main() {
    println!("{} minutes", trip_minutes(120, 90)); // 120 km/h, for 90 km
}
