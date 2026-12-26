// TODO, part 1: in C, `bill` is 100, and somebody calls add_twice(&bill, &bill). What is `bill`
// afterwards? Go through the two lines of the function by hand, and fill in the blank.
// TODO, part 2: `main` should add 100 twice to the 100 that are there, and get 300. Repair the call
// in Rust. Leave `add_twice` as it is.

const IN_C: i32 = __;

fn add_twice(total: &mut i32, extra: &i32) {
    *total += *extra;
    *total += *extra;
}

fn main() {
    let mut bill = 100;
    add_twice(&mut bill, &bill);
    println!("In C: {IN_C}");
    println!("In Rust: {bill}");
}
