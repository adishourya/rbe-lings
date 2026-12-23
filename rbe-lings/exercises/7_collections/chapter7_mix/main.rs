// The expenses now come as text, one a line: name, category and cents, with commas.
//
// TODO:
// - expense.rs: `parse(text)` gives back all expenses it could read (a Vec) and the number of
//   lines it couldn't. The cents are already a number, thanks to `to_number`.
// - report.rs: `by_category(expenses)` gives lines like the first two below, sorted by category.
//   The name is 7 wide on the left, and the amount 6 on the right.
// - here: finish `main`, so that it also prints every expense, as below.
//
//     food     7.55
//     travel   2.80
//     unread lines: 1
//     Tea 3.50
//     Cake 4.05
//     Bus 2.80

mod expense;
mod report;

fn main() {
    let text = "Tea,food,350\nCake,food,405\noops\nBus,travel,280\n";
    let (expenses, unread) = expense::parse(text);
}
