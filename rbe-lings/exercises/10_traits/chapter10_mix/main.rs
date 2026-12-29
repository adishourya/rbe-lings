// GOAL
//   Go on with the expense program, now with traits. There are three files: main.rs (this one),
//   money.rs and expense.rs. `o` goes through them.
//
// DO
//   1. In money.rs, make a public struct `Cents(i32)` with `Display`: 350 is "3.50", and it obeys
//      a width, as in `{:>8}`. Give it `+=` (`AddAssign`), and whatever else `main` needs.
//   2. In expense.rs, make a public enum `Category` with `Food` and `Travel`. Its `Display` gives
//      "food" or "travel". Its `FromStr` reads the same two words. For any other word, the error
//      is a String like "soup: unknown category".
//   3. In expense.rs, make a public struct `Expense` with a name, a category and `cents` (a public
//      `Cents`). Its `FromStr` reads "Tea,food,350", with a String as the error.
//   4. Its `Display` gives a line as below: the name and the category in brackets together 16 wide
//      on the left, and the amount 8 wide on the right.
//
// RULES
//   - Leave main.rs as it is.
//
// PRINTS, when it's right
//   Tea (food)          3.50
//   Bus (travel)        2.80
//   Total               6.30
//   soup: unknown category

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
