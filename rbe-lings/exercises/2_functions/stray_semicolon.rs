// GOAL
//   Three functions should give a number back, and don't. Repair them.
//
// DO
//   1. `double(cents)` should give back twice the cents.
//   2. `after_discount(cents, percent)` should print the discount, as it does now, and then give
//      back the price without the discount.
//   3. `to_cents(euros)` should give back the euros in cents.
//
// RULES
//   - Leave `main` and the calculations that are there as they are.
//
// PRINTS, when it's right
//   700
//   You save 150 cents
//   850
//   1200
//
// `rbe` also calls your functions with other values than `main` does.

fn double(cents: i32) -> i32 {
    cents * 2;
}

fn after_discount(cents: i32, percent: i32) -> i32 {
    let discount = cents * percent / 100;
    println!("You save {discount} cents");
}

fn to_cents(euros: i32) {
    euros * 100
}

fn main() {
    println!("{}", double(350));
    println!("{}", after_discount(1000, 15));
    println!("{}", to_cents(12));
}
