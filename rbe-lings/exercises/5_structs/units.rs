// `trip_minutes` compiles, but the two numbers in `main` are swapped, and nobody noticed.
//
// TODO: make the structs `Km(i32)` and `KmPerHour(i32)`, and use them in the function and in
// `main`. Then the swap no longer compiles, so correct it. The function still gives back an i32.

fn trip_minutes(distance: i32, speed: i32) -> i32 {
    distance * 60 / speed
}

fn main() {
    println!("{} minutes", trip_minutes(120, 90)); // 120 km/h, for 90 km
}
