// The expense program gets categories, and a search that may find nothing.
//
// TODO in expense.rs:
// - `Category`: Food, Travel with the km (i32), and Other with a note (String)
// - `Expense` with a name, cents, and a category. `line()` gives lines like those below.
// - `over_budget()`: food may cost 1000 cents, travel 20 cents a km, and others anything
// - `first_over(expenses, limit)`: borrows the first expense over the limit, if there is one. It
//   takes a slice, `&[Expense]`.
// And here: print what `first_over` finds, or "nothing over 50 euro".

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
