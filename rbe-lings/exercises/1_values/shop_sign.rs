// GOAL
//   Print a sign for a shop, with a text in quotes, a letter, and two bools.
//
// DO
//   1. Repair the line `let size`: a `char` needs the other kind of quotes.
//   2. Replace `__` by a comparison that asks whether `price` is 0.
//   3. Repair the line that prints Welcome, so that the quotes around Luna are printed too.
//
// RULES
//   - Leave `price` at 300, and leave the other `println!` lines as they are.
//
// PRINTS, when it's right
//   Welcome to "Luna"
//   Size: L
//   Open: true
//   Free today: false

fn main() {
    let price = 300;
    let size: char = "L";
    let is_free = __;

    println!("Welcome to "Luna"");
    println!("Size: {size}");
    println!("Open: {}", true);
    println!("Free today: {is_free}");
}
