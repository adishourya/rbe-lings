// The start of an expense program that later chapters go on with. This time you divide it up.
//
// TODO:
// - money.rs: `print_row(cents)` prints an amount like 3.50
// - report/week.rs: `print(monday, tuesday, wednesday)` prints the four lines, using money.rs
// - report.rs: brings in week.rs, so that main can call `report::week::print`
//
// It should print exactly:
//
//     Mon      3.50
//     Tue      0.00
//     Wed     12.00
//     Total   15.50
//
// The names are 5 wide on the left (`{:<5}`), and the euros 5 wide on the right (`{:>5}`).

fn main() {
    report::week::print(350, 0, 1200);
}
