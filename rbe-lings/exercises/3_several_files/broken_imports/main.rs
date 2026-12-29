// GOAL
//   Repair how three files find each other: main.rs (this one), money.rs and shop.rs. `o` goes
//   through them.
//
// DO
//   1. Find and fix the four mistakes. They're all about `mod`, `use`, paths and `pub`.
//   2. Submit after each fix: the first error tells you where to look next.
//
// RULES
//   - Announce each of the two modules once, here in main.rs, and nowhere else.
//   - Leave the calculations, the printed texts and the body of `main` as they are.
//
// PRINTS, when it's right
//   Tea 3.50
//   Sold: 3 for 10.50

mod shop;

use crate::shop::sell_tea;

fn main() {
    shop::print_tea();
    sell_tea(3);
}
