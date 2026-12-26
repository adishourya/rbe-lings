const IN_C: i32 = 400;

fn add_twice(total: &mut i32, extra: &i32) {
    *total += *extra;
    *total += *extra;
}

fn main() {
    let mut bill = 100;
    let extra = bill; // a copy, which stays the same
    add_twice(&mut bill, &extra);
    println!("In C: {IN_C}");
    println!("In Rust: {bill}");
}
