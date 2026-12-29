// GOAL
//   Build a library with tests and an example in its documentation. It's a package with
//   src/lib.rs, src/parse.rs, src/main.rs (this file) and Cargo.toml. `o` goes through them. The
//   library is called `expenses`.
//
// DO
//   1. In lib.rs, announce parse.rs as a public module.
//   2. In lib.rs, write the public function `total(expenses)`: it takes a `&[parse::Expense]` and
//      gives back the sum of the cents. Above it, write a `///` comment with an example between
//      two lines of three backticks. The example runs as a test.
//   3. In parse.rs, write one test for a normal text, and one for a text with an empty line in the
//      middle. An empty line should simply be skipped, so the second test fails at first.
//   4. In parse.rs, correct `parse`.
//   5. Here, finish `main`: read `text` with the library, and print the number of expenses and
//      their total, as below. If `parse` gives an error, print the error instead.
//
// RULES
//   - Leave `text` and Cargo.toml as they are.
//
// PRINTS, when it's right
//   2 expenses, 7.55

fn main() {
    let text = "Tea,350\nCake,405";
}
