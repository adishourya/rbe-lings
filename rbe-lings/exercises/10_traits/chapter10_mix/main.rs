// The expense program, with the right promises. `main` is finished.
//
// TODO in money.rs: `Cents(i32)` with Display (obeying a width), `+=`, and what `main` needs
// besides.
// TODO in expense.rs: `Category` (Food, Travel) and `Expense`, both with Display and FromStr. The
// errors are Strings. An expense is read from "Tea,food,350", and looks like the lines below: name
// and category together 16 wide on the left, the amount 8 on the right.
//
//     Tea (food)          3.50
//     Bus (travel)        2.80
//     Total               6.30
//     soup: unknown category

mod expense;
mod money;

use expense::Expense;
use money::Cents;

fn main() {
    let mut total = Cents::default();
    for line in ["Tea,food,350", "Bus,travel,280", "Soup,soup,1"] {
        match line.parse::<Expense>() {
            Ok(e) => {
                println!("{e}");
                total += e.cents;
            }
            Err(message) => {
                println!("{:<16}{total:>8}", "Total");
                println!("{message}");
            }
        }
    }
}
