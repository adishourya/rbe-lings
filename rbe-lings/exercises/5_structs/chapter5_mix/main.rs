// The expense program, now with types. `main` shows what you need.
//
// TODO:
// - expense.rs: a struct `Expense` with a date, a name and cents. `new`, and `line()`, which gives
//   back a line as below: the name 8 wide on the left, the amount 8 wide on the right.
// - log.rs: a struct `Log` that keeps the text of all lines, the total, and the name of the highest
//   expense with its amount. Its fields are private. `new()`, `add(expense)`, `text()`, `total()`
//   (a line as below: "Total" 19 wide on the left, the amount 8 wide on the right) and `highest()`.

fn main() {
    let mut log = Log::new();
    log.add(Expense::new("2026-12-01", "Tea", 350));
    log.add(Expense::new("2026-12-24", "Tree", 2995));

    print!("{}", log.text());
    println!("{}", log.total());
    println!("highest: {}", log.highest());
}
