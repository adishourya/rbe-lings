use money::print_amount;
use std::cmp::{max, min};
use std::f64::consts::PI;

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
