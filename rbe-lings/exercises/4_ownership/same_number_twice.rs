// GOAL
//   See what goes wrong in C when two pointers lead to one number, and what Rust does about it.
//
// DO
//   1. In C, `bill` is 100, and somebody calls add_twice(&bill, &bill). There, `total` and `extra`
//      both point to `bill`. Go through the two lines of `add_twice` by hand, and replace `__` by
//      what `bill` is afterwards.
//   2. In Rust, that call doesn't compile. Repair it in `main`: the number to add should be a 100
//      that isn't `bill` itself, so that `bill` ends as 100 + 100 + 100.
//
// RULES
//   - Leave `add_twice` as it is. The call still begins with `add_twice(&mut bill`.
//
// PRINTS
//   Two lines: "In C: " with the number you worked out, and "In Rust: 300".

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
