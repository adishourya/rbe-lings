// GOAL
//   Use short names with the help of `use`.
//
// DO
//   1. Add a `use` line for `print_amount`, which is in the module `money` below.
//   2. Add a `use` line for `max` and `min`, which are both in `std::cmp`.
//   3. Add a `use` line for `PI`, which is in `std::f64::consts`.
//
// RULES
//   - Leave `main` and the module `money` as they are.
//
// PRINTS, when it's right
//   Highest: 12.00
//   Lowest: 0.80
//   Circle: 78.54

mod money {
    pub fn print_amount(cents: i32) {
        println!("{}.{:02}", cents / 100, cents % 100);
    }
}

fn main() {
    print!("Highest: ");
    print_amount(max(350, 1200));
    print!("Lowest: ");
    print_amount(min(350, 80));
    println!("Circle: {:.2}", PI * 5.0 * 5.0);
}
