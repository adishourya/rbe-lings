// Ticket prices: under 4 years free, under 18 for 600 cents, 65 and over for 800, others for 1200.
//
// TODO: finish `ticket`. Then write `is_weekend(day)`, where 1 is Monday and 7 is Sunday. It gives
// back a bool.

fn ticket(age: i32) -> i32 {
    if age < 4 {
        0
    }
}

fn main() {
    println!("{} {} {} {}", ticket(2), ticket(10), ticket(30), ticket(70));
    println!("{}", is_weekend(6));
}
