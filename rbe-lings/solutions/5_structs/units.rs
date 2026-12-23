struct Km(i32);
struct KmPerHour(i32);

fn trip_minutes(distance: Km, speed: KmPerHour) -> i32 {
    distance.0 * 60 / speed.0
}

fn main() {
    println!("{} minutes", trip_minutes(Km(90), KmPerHour(120)));
}
