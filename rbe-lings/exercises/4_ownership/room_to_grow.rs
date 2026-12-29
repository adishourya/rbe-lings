// GOAL
//   Find out when the letters of a text have to move because it grows.
//
// DO
//   1. Finish `fits(text, more)`: give back whether `text` has enough free room (`capacity()`
//      minus `len()`) for all letters of `more`. If they fit exactly, that's enough.
//   2. Finish `add(text, more)`: put `more` at the end of `text`, and give back whether its first
//      letter is still at the same address as before. Keep the address (`as_ptr()`) before you
//      add.
//
// RULES
//   - Compare to get the answers: the words `true` and `false` may not be in your code.
//   - Leave `main` as it is.
//
// PRINTS, when it's right
//   There is room for the cake: true
//   The letters stayed in place: true
//   Room for letters in all: 12
//   There is room for the jam: false
//   There is more room than before: true
//   Tea and cake and jam
//
// `rbe` also calls your functions with other values than `main` does.

fn fits(text: &String, more: &String) -> bool {
    false
}

fn add(text: &mut String, more: &String) -> bool {
    false
}

fn main() {
    let (cake, jam) = (String::from(" and cake"), String::from(" and jam"));
    let mut order = String::with_capacity(12);
    order.push_str("Tea");

    println!("There is room for the cake: {}", fits(&order, &cake));
    println!("The letters stayed in place: {}", add(&mut order, &cake));
    println!("Room for letters in all: {}", order.capacity());

    println!("There is room for the jam: {}", fits(&order, &jam));
    add(&mut order, &jam); // whether they stay now depends on what's behind them
    println!("There is more room than before: {}", order.capacity() > 12);
    println!("{order}");
}
