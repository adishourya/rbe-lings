// This exercise has two files. `o` shows the other one, and `e` edits the one you see.
//
// TODO: move the module to money.rs.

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
