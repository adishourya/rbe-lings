mod money;
mod shop;

use crate::shop::sell_tea;

fn main() {
    shop::print_tea();
    sell_tea(3);
}
