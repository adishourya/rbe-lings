// GOAL
//   Read expenses, with errors that say in which line the problem is. There are two files: main.rs
//   (this one) and expense.rs. `o` shows the other one.
//
// DO
//   1. In expense.rs, make a public enum `ParseError` for three problems: there's no comma, the
//      amount isn't a number, or the amount is below zero.
//   2. Write `total(text)`: it adds up lines like "Tea,350" and gives back Ok with the sum (i32).
//      At the first problem, it gives back an Err with a tuple: the number of the line, counted
//      from 1, and the `ParseError`.
//   3. Write `message(error)`: it takes a `&ParseError` and gives back a String. These are the
//      texts after "line 2: ", "line 3: " and "line 1: " below.
//
// RULES
//   - Leave main.rs as it is.
//   - Use `?` at least once. Don't use `unwrap()`, `expect(...)` or `panic!`.
//
// PRINTS, when it's right
//   Total 7.55
//   line 2: no comma in "Cake 405"
//   line 3: "x" isn't an amount
//   line 1: -5 is below zero

mod expense;

fn main() {
    for text in [
        "Tea,350\nCake,405",
        "Tea,350\nCake 405",
        "a,1\nb,2\nc,x",
        "Tea,-5",
    ] {
        match expense::total(text) {
            Ok(cents) => println!("Total {}.{:02}", cents / 100, cents % 100),
            Err((line, error)) => println!("line {line}: {}", expense::message(&error)),
        }
    }
}
