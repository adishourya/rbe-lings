mod money;

fn main() {
    print!("Tea: ");
    money::print_price(350);
    print!("with tip: ");
    money::print_price(money::with_tip(350));
}
