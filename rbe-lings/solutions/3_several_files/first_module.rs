mod money {
    pub fn print_price(cents: i32) {
        println!("{}.{:02}", cents / 100, cents % 100);
    }

    fn percent_of(cents: i32, percent: i32) -> i32 {
        cents * percent / 100
    }

    pub fn with_tip(cents: i32) -> i32 {
        cents + percent_of(cents, 10)
    }
}

fn main() {
    print!("Tea: ");
    money::print_price(350);
    print!("with tip: ");
    money::print_price(money::with_tip(350));
}
