// Nothing is wrong with the calculations here, only with how the files find each other.
//
// TODO: submit, read the first error, fix it, and submit again. There are four mistakes, spread
// over the three files.

mod shop;

use crate::shop::sell_tea;

fn main() {
    shop::print_tea();
    sell_tea(3);
}
