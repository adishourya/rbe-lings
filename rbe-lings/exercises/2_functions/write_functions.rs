// GOAL
//   Write three functions from a description.
//
// DO
//   1. `minutes(hours, minutes)` takes two i32 and gives back the whole time in minutes, as an
//      i32. minutes(2, 15) is 135.
//   2. `celsius(fahrenheit)` takes an f64 and gives back an f64: subtract 32, then multiply by 5
//      and divide by 9.
//   3. `change(paid, price)` takes two amounts in cents (i32) and gives back what the customer
//      gets back, in cents (i32).
//
// RULES
//   - Leave `main` as it is. It shows how the functions are called.
//
// PRINTS, when it's right
//   135 minutes
//   20.0 degrees
//   750 cents back
//
// `rbe` also calls your functions with other values than `main` does.

fn main() {
    println!("{} minutes", minutes(2, 15));
    println!("{:.1} degrees", celsius(68.0));
    println!("{} cents back", change(2000, 1250));
}
