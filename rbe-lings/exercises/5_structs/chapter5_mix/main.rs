// GOAL
//   Build the expense program again, now with types. There are three files: main.rs (this one),
//   expense.rs and log.rs. `o` goes through them.
//
// DO
//   1. In expense.rs, make a public struct `Expense` with a date, a name (both String) and cents
//      (i32).
//   2. Write `Expense::new(date, name, cents)`, which gets the two texts as `&str`.
//   3. Write the method `line()`: it gives back a String with the date, a space, the name 8 wide
//      on the left, and the amount 8 wide on the right, as below.
//   4. In log.rs, make a public struct `Log` with private fields. It keeps the text of all lines,
//      the total, and the name and amount of the highest expense.
//   5. Write `Log::new()`, an empty log, and `add(expense)`, which takes an `Expense` and brings
//      all fields up to date.
//   6. Write `text()`: all lines, each with a line break at the end. Write `highest()`: the name
//      of the highest expense.
//   7. Write `total()`: a String with "Total" 19 wide on the left, and the total 8 wide on the
//      right.
//   8. Here, above `main`, announce both modules and bring in both types.
//
// RULES
//   - Leave `main` itself and `euros` as they are.
//   - Calculate the total. Don't write 3345 or 33.45 yourself.
//
// PRINTS, when it's right
//   2026-12-01 Tea         3.50
//   2026-12-24 Tree       29.95
//   Total                 33.45
//   highest: Tree

fn main() {
    let mut log = Log::new();
    log.add(Expense::new("2026-12-01", "Tea", 350));
    log.add(Expense::new("2026-12-24", "Tree", 2995));

    print!("{}", log.text());
    println!("{}", log.total());
    println!("highest: {}", log.highest());
}
