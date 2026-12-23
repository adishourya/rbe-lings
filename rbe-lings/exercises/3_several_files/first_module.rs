// TODO: put the three functions in a module called `money`, and make `main` use them from there.
// Only make public what `main` needs.

fn print_price(cents: i32) {
    println!("{}.{:02}", cents / 100, cents % 100);
}

fn percent_of(cents: i32, percent: i32) -> i32 {
    cents * percent / 100
}

fn with_tip(cents: i32) -> i32 {
    cents + percent_of(cents, 10)
}

fn main() {
    print!("Tea: ");
    print_price(350);
    print!("with tip: ");
    print_price(with_tip(350));
}
