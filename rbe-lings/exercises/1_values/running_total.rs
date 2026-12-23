// The total should grow as we order.
// TODO: make it compile. Then finish the last step, so that it ends with "With tip: 8".

fn main() {
    let total = 3;
    println!("After tea: {total}");

    total += 4;
    println!("After cake: {total}");

    // TODO: add a tip of 1 to the total here.

    println!("With tip: {total}");
}
