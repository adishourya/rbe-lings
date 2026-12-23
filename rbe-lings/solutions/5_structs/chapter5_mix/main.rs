mod expense;
mod log;

use expense::Expense;
use log::Log;

fn main() {
    let mut log = Log::new();
    log.add(Expense::new("2026-12-01", "Tea", 350));
    log.add(Expense::new("2026-12-24", "Tree", 2995));

    print!("{}", log.text());
    println!("{}", log.total());
    println!("highest: {}", log.highest());
}
