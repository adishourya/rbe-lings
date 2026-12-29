// GOAL
//   Choose a price by age, and recognise the weekend.
//
// DO
//   1. Finish `ticket(age)`, which gives back the price in cents: under 4 years 0, from 4 to 17
//      years 600, from 18 to 64 years 1200, from 65 years 800.
//   2. Write `is_weekend(day)`. `day` is an i32: 1 is Monday and 7 is Sunday. It gives back a
//      bool, true for 6 and 7.
//
// RULES
//   - Leave `main` as it is.
//
// PRINTS, when it's right
//   0 600 1200 800
//   true
//
// `rbe` also calls your functions with other values than `main` does.

fn ticket(age: i32) -> i32 {
    if age < 4 {
        0
    }
}

fn main() {
    println!("{} {} {} {}", ticket(2), ticket(10), ticket(30), ticket(70));
    println!("{}", is_weekend(6));
}
