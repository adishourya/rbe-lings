// GOAL
//   Start an expense program that later chapters go on with, divided over four files: main.rs
//   (this one), money.rs, report.rs and report/week.rs. `o` goes through them.
//
// DO
//   1. In money.rs, write `print_row(cents)`: it prints an i32 amount as euros and cents and ends
//      the line. The euros are 5 wide on the right (`{:>5}`).
//   2. In report/week.rs, write `print(monday, tuesday, wednesday)`, with three i32 amounts in
//      cents. It prints the four lines below. The names are 5 wide on the left (`{:<5}`), and
//      `print_row` prints the amounts.
//   3. In report.rs, announce `week`, so that `main` can reach it.
//   4. Here, above `main`, announce `money` and `report`.
//
// RULES
//   - Leave `main` itself as it is.
//   - In week.rs, get to money.rs with a path or `use` that begins with `crate::`.
//   - Calculate the total. Don't write 1550 or 15.50 yourself.
//
// PRINTS, when it's right
//   Mon      3.50
//   Tue      0.00
//   Wed     12.00
//   Total   15.50

fn main() {
    report::week::print(350, 0, 1200);
}
