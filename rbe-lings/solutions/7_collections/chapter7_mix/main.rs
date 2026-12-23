mod expense;
mod report;

use expense::euros;

fn main() {
    let text = "Tea,food,350\nCake,food,405\noops\nBus,travel,280\n";
    let (expenses, unread) = expense::parse(text);
    print!("{}", report::by_category(&expenses));
    println!("unread lines: {unread}");
    for e in &expenses {
        println!("{} {}", e.name, euros(e.cents));
    }
}
