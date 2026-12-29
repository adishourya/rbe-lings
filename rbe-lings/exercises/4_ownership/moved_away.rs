// GOAL
//   Give Ben a text of his own, so that Ann can change hers.
//
// DO
//   1. `let ben = ann;` moves the text. Change that line, so that `ben` gets a copy, and `ann`
//      still has the original.
//   2. Look at `same_cups = cups`: does it have the same problem? Only change it if the compiler
//      complains.
//
// RULES
//   - Leave the `println!` lines as they are.
//
// PRINTS, when it's right
//   Ann ordered tea
//   Ben ordered tea
//   Then Ann added cake: tea and cake
//   Ben still has: tea
//   2 cups

fn main() {
    let mut ann = String::from("tea");
    let ben = ann;
    println!("Ann ordered {ann}");
    println!("Ben ordered {ben}");

    ann.push_str(" and cake");
    println!("Then Ann added cake: {ann}");
    println!("Ben still has: {ben}");

    let cups = 2;
    let same_cups = cups;
    println!("{cups} cups");
}
