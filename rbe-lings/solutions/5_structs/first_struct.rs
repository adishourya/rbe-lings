struct Trip {
    place: String,
    days: i32,
    cents_per_day: i32,
}

fn trip(place: &str, days: i32, cents_per_day: i32) -> Trip {
    Trip {
        place: String::from(place),
        days,
        cents_per_day,
    }
}

fn cost(trip: &Trip) -> i32 {
    trip.days * trip.cents_per_day
}

fn one_more_day(trip: &mut Trip) {
    trip.days += 1;
}

fn main() {
    let mut rome = trip("Rome", 3, 9000);
    one_more_day(&mut rome);
    println!("{}: {} days, {} cents", rome.place, rome.days, cost(&rome));
}
