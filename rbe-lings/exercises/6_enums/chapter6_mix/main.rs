// GOAL
//   Give the expenses categories, and write a search that may find nothing. There are two files:
//   main.rs (this one) and expense.rs. `o` shows the other one.
//
// DO
//   1. In expense.rs, make a public enum `Category` with `Food`, `Travel(i32)` with the km, and
//      `Other(String)` with a note.
//   2. Make a public struct `Expense` with a name (String), cents (i32) and a category. Write
//      `Expense::new(name, cents, category)`, which gets the name as a `&str`.
//   3. Write the method `line()`: it gives back a String like the first three lines below.
//   4. Write the method `over_budget()`: it gives back a bool. Food may cost up to 1000 cents,
//      travel up to 20 cents a km, and other things as much as they like.
//   5. Write `first_over(expenses, limit)`: it takes a `&[Expense]` and an i32. It gives back an
//      `Option` with a reference to the first expense that costs more than `limit`.
//   6. At the end of `main`, use `found`: print the name of the expense if there is one, and
//      otherwise "nothing over 50 euro".
//
// RULES
//   - Leave the lines that are already in `main` as they are.
//   - Don't use `unwrap()`.
//
// PRINTS, when it's right
//   Tea: 3.50 (food)
//   Bus: 2.80 (travel, 12 km)
//   Gift: 20.00 (other: for Ben)
//   Bus is over budget
//   nothing over 50 euro

mod expense;

use expense::{Category, Expense, first_over};

fn main() {
    let all = [
        Expense::new("Tea", 350, Category::Food),
        Expense::new("Bus", 280, Category::Travel(12)),
        Expense::new("Gift", 2000, Category::Other(String::from("for Ben"))),
    ];
    for e in &all {
        println!("{}", e.line());
    }
    for e in &all {
        if e.over_budget() {
            println!("{} is over budget", e.name);
        }
    }
    let found = first_over(&all, 5000);
}
