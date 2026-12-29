// GOAL
//   This program has references that break the rule "many `&`, or one `&mut`". Repair it.
//
// DO
//   1. Make the program compile. You may move lines, and remove references that aren't needed.
//
// RULES
//   - Keep the three `println!` lines and both `push_str` calls. You may move them, and call
//     `push_str` on another variable.
//   - Don't use `clone`.
//
// PRINTS, when it's right
//   First: tea
//   Now: tea, cake, jam
//   Length: 14

fn main() {
    let mut order = String::from("tea");

    let look = &order;
    let one = &mut order;
    let two = &mut order;

    one.push_str(", cake");
    two.push_str(", jam");

    println!("First: {look}");
    println!("Now: {order}");
    println!("Length: {}", order.len());
}
