// GOAL
//   Move a module into a file of its own. There are two files: main.rs (this one) and money.rs. In
//   `rbe`, `o` shows the other file, and `e` edits the one you see.
//
// DO
//   1. Move the two functions from here to money.rs, without the `mod money { }` around them.
//   2. In this file, replace the whole block `mod money { ... }` by the line `mod money;`.
//
// RULES
//   - Leave the functions and `main` as they are.
//
// PRINTS, when it's right
//   Tea: 3.50
//   with tip: 3.85

mod money {
    pub fn print_price(cents: i32) {
        println!("{}.{:02}", cents / 100, cents % 100);
    }

    pub fn with_tip(cents: i32) -> i32 {
        cents + cents * 10 / 100
    }
}

fn main() {
    print!("Tea: ");
    money::print_price(350);
    print!("with tip: ");
    money::print_price(money::with_tip(350));
}
