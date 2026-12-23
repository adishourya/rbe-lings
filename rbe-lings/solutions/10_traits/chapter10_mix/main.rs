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
