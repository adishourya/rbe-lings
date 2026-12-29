// GOAL
//   Calculate the average price of a cup, in euros, from an amount in cents.
//
// DO
//   1. Repair only the line `let average: f64 = ...`. It mixes whole numbers and decimals, so
//      convert `total_cents` and `cups` with `as`.
//
// RULES
//   - Leave the other lines as they are.
//
// PRINTS, when it's right
//   Average: 3.5 euro

fn main() {
    let total_cents = 1050;
    let cups = 3;

    let average: f64 = total_cents / cups / 100.0;

    println!("Average: {average} euro");
}
