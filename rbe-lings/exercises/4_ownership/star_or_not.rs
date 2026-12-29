// GOAL
//   Tell a reference from the number it points to. None of the five functions compiles yet.
//
// DO
//   1. `add_tip` should add the tip to the bill.
//   2. `clear` should set the bill to 0.
//   3. `is_free` should return whether the price is 0.
//   4. `same_price` should return whether both prices are the same number.
//   5. `first_price` should return the first of the two prices.
//
// RULES
//   - In each function, only add or remove a `*` or a `&`, and only below its first line.
//   - Leave `main` as it is.
//
// PRINTS, when it's right
//   1350 false
//   0 true
//   true 350
//
// `rbe` also calls your functions with other values than `main` does.

fn add_tip(bill: &mut i32, tip: &i32) {
    bill += tip;
}

fn clear(bill: &mut i32) {
    bill = 0;
}

fn is_free(cents: &i32) -> bool {
    cents == 0
}

fn same_price(first: &i32, second: &i32) -> bool {
    *first == second
}

fn first_price(prices: &(i32, i32)) -> i32 {
    &prices.0
}

fn main() {
    let mut bill = 1250;
    add_tip(&mut bill, &100);
    println!("{bill} {}", is_free(&bill));
    clear(&mut bill);
    println!("{bill} {}", is_free(&bill));
    println!("{} {}", same_price(&350, &350), first_price(&(350, 405)));
}
