// GOAL
//   Put three functions into a module, and use them from outside.
//
// DO
//   1. Put `print_price`, `percent_of` and `with_tip` into `mod money { ... }`, in this file.
//   2. Add `pub` to the functions that `main` calls, and only to those.
//   3. In `main`, call them as `money::print_price(...)` and `money::with_tip(...)`.
//
// RULES
//   - Leave what the functions do as it is, and don't add a `use` line.
//
// PRINTS, when it's right
//   Tea: 3.50
//   with tip: 3.85

fn print_price(cents: i32) {
    println!("{}.{:02}", cents / 100, cents % 100);
}

fn percent_of(cents: i32, percent: i32) -> i32 {
    cents * percent / 100
}

fn with_tip(cents: i32) -> i32 {
    cents + percent_of(cents, 10)
}

fn main() {
    print!("Tea: ");
    print_price(350);
    print!("with tip: ");
    print_price(with_tip(350));
}
