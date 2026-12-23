use crate::money;

pub fn print_tea() {
    print!("Tea ");
    money::format_line(350);
}

pub fn sell_tea(cups: i32) {
    print!("Sold: {cups} for ");
    money::format_line(cups * 350);
}
