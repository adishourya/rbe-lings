// GOAL
//   Print a receipt with neat columns. All amounts are in cents.
//
// DO
//   1. Below the line for Tea, add a line that prints Cake and its price in the same way.
//   2. Add a line that prints Total, and the sum of `tea` and `cake`, in the same way.
//
// RULES
//   - The first line is right: leave it as it is, and use the same widths (names 8 wide on the
//     left, euros 6 wide on the right).
//   - Calculate the total from `tea` and `cake`. Don't write 755 or 7.55 yourself.
//
// PRINTS, when it's right
//   Tea          3.50
//   Cake         4.05
//   Total        7.55

fn main() {
    let tea = 350;
    let cake = 405;

    println!("{:<8}{:>6}.{:02}", "Tea", tea / 100, tea % 100);
}
