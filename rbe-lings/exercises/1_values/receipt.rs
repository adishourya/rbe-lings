// A receipt, with the names 8 wide on the left and the euros 6 wide on the right:
//
//     Tea          3.50
//     Cake         4.05
//     Total        7.55
//
// The first line is done, and works. Amounts are in cents.
// TODO: add the other two lines. Calculate the total from `tea` and `cake`.

fn main() {
    let tea = 350;
    let cake = 405;

    println!("{:<8}{:>6}.{:02}", "Tea", tea / 100, tea % 100);
}
