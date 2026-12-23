pub fn print_price(cents: i32) {
    println!("{}.{:02}", cents / 100, cents % 100);
}

pub fn with_tip(cents: i32) -> i32 {
    cents + cents * 10 / 100
}
