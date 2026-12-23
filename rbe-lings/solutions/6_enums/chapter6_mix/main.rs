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
    match first_over(&all, 5000) {
        Some(e) => println!("found {}", e.line()),
        None => println!("nothing over 50 euro"),
    }
}
