// GOAL
//   Change the value that a reference points to, and make a reference point to another value.
//
// DO
//   1. Finish `move_all(from, to)`: add the number that `from` points to, to the number that `to`
//      points to. Then set the number that `from` points to, to 0.
//   2. Finish `change_order(order)`: replace the whole text by "Water".
//   3. In `main`, replace the line `// here` by one line that makes `price` point to `cake`.
//
// RULES
//   - Leave the rest of `main` as it is. `tea` and `cake` keep their values.
//
// PRINTS, when it's right
//   0 1550
//   Water
//   350
//   405 350 405
//
// `rbe` also calls your functions with other values than `main` does.

fn move_all(from: &mut i32, to: &mut i32) {
    // step 1
}

fn change_order(order: &mut String) {
    // step 2
}

fn main() {
    let (mut front, mut back) = (1250, 300);
    move_all(&mut front, &mut back);
    println!("{front} {back}");

    let mut order = String::from("Tea");
    change_order(&mut order);
    println!("{order}");

    let (tea, cake) = (350, 405);
    let mut price = &tea;
    println!("{price}");
    // here
    println!("{price} {tea} {cake}");
}
