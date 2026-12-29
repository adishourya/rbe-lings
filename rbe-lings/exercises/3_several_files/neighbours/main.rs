// GOAL
//   Let one file use a function from another. There are three files: main.rs (this one), money.rs
//   and shop.rs. `o` goes through them.
//
// DO
//   1. In main.rs, announce the module `money` too.
//   2. In shop.rs, make `print_line` known. It's in money.rs. Either add a `use` line, or write
//      the whole path at each call.
//
// RULES
//   - Announce both modules here in main.rs, and nowhere else.
//   - Leave `main`, the calculations, and money.rs as they are.
//
// PRINTS, when it's right
//   Tea: 3.50
//   Cake: 4.05
//   Together: 7.55

mod shop;

fn main() {
    shop::print_menu();
}
