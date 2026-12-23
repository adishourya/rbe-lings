// TODO: write three functions below. `main` shows how they're used.
//
// - `minutes(hours, minutes)`: the whole time in minutes. minutes(2, 15) is 135.
// - `celsius(fahrenheit)`: from f64 to f64. Subtract 32, then multiply by 5 and divide by 9.
// - `change(paid, price)`: what the customer gets back, in cents.
//
// Whole numbers are i32 here.

fn main() {
    println!("{} minutes", minutes(2, 15));
    println!("{:.1} degrees", celsius(68.0));
    println!("{} cents back", change(2000, 1250));
}
