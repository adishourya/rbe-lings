// GOAL
//   Let a total grow with each order.
//
// DO
//   1. Make the program compile: change the line that creates `total`, so that it may change
//      later.
//   2. At the TODO in `main`, write one line that adds 1 to `total`.
//
// RULES
//   - Leave the `println!` lines as they are.
//
// PRINTS, when it's right
//   After tea: 3
//   After cake: 7
//   With tip: 8

fn main() {
    let total = 3;
    println!("After tea: {total}");

    total += 4;
    println!("After cake: {total}");

    // TODO: add a tip of 1 to the total here.

    println!("With tip: {total}");
}
