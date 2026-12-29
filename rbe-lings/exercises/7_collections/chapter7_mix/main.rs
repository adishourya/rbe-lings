// GOAL
//   Read expenses from a text, one a line: name, category and cents, with commas. There are three
//   files: main.rs (this one), expense.rs and report.rs. `o` goes through them.
//
// DO
//   1. In expense.rs, write `parse(text)`. It gives back a tuple: a `Vec<Expense>` with every line
//      it could read, and the number of lines it couldn't read. Use `to_number` for the cents.
//   2. In report.rs, write `by_category(expenses)`: it gives back a String with one line for each
//      category, sorted by name. The name is 7 wide on the left, and the sum 6 wide on the right.
//   3. Finish `main`: print what `by_category` gives back, then the number of unread lines, and
//      then each expense with its name and amount, as below.
//
// RULES
//   - Leave `Expense`, `to_number`, `euros` and the lines that are already in `main` as they are.
//   - Collect the sums in a `HashMap`. Don't use `unwrap()`, and don't write 755 or 7.55 yourself.
//
// PRINTS, when it's right
//   food     7.55
//   travel   2.80
//   unread lines: 1
//   Tea 3.50
//   Cake 4.05
//   Bus 2.80

mod expense;
mod report;

fn main() {
    let text = "Tea,food,350\nCake,food,405\noops\nBus,travel,280\n";
    let (expenses, unread) = expense::parse(text);
}
