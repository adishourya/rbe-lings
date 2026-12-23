// TODO: this doesn't compile, because the names used in `main` are too short. Don't change `main`.
// Add three `use` lines instead: one for `money`, one for `max` and `min` (both in std::cmp), and
// one for PI (in std::f64::consts).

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
