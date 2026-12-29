// GOAL
//   Add up and count down with `for`.
//
// DO
//   1. Finish `sum_to(n)`: give back 1 + 2 + ... + n.
//   2. Finish `savings(weeks)`: you put away 100 cents in week 1, 200 in week 2, 300 in week 3,
//      and so on. Give back the sum of all these amounts, up to and including the last week.
//   3. Finish `countdown(from)`: print the numbers from `from` down to 1, one a line, and then
//      "Go!" on a line of its own. It gives nothing back.
//
// RULES
//   - Use a `for` loop in each function.
//   - Leave `main` as it is.
//
// PRINTS, when it's right
//   55
//   137800
//   3
//   2
//   1
//   Go!
//
// `rbe` also calls your functions with other values than `main` does.

fn sum_to(n: i32) -> i32 {
    0
}

fn savings(weeks: i32) -> i32 {
    0
}

fn countdown(from: i32) {}

fn main() {
    println!("{}", sum_to(10));
    println!("{}", savings(52));
    countdown(3);
}
