// GOAL
//   Work out which `price` is meant when there are several with the same name.
//
// DO
//   1. Replace the first `__` by the value `price` has on that line, inside the inner braces.
//   2. Replace the second `__` by the value `price` has on that line, after the inner braces.
//
// RULES
//   - Write only the number, like 7 or 7.5. Don't write `price` or a calculation.
//   - Change nothing else.
//
// PRINTS
//   Your two numbers, after "Inside: " and "Outside: ". They aren't shown here, because they're
//   the answer.

fn main() {
    let price = 2550;
    let price = price as f64 / 100.0;
    {
        let price = 5;
        let price = price * 2;
        println!("Inside: {}", __); // what is `price` here?
    }
    println!("Outside: {}", __); // and here?
}
