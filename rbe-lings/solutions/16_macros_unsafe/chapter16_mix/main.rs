mod expense;
mod report;
mod settings;

use expense::Expense;
use report::Report;

fn main() {
    let settings = "# monthly\nfood = 700\ntravel = 5000\n";
    let expenses = "Tea,food,350\nCake,food,405\n\nBus,travel,280\nSoup,food\n";

    let budgets = settings::parse(settings);
    let lines: Vec<&str> = expenses.lines().filter(|l| !l.trim().is_empty()).collect();
    let good: Vec<Expense> = lines.iter().filter_map(|l| l.parse().ok()).collect();
    let skipped = lines.len() - good.len();
    print!("{}", Report::new(&good, &budgets, skipped));
}
