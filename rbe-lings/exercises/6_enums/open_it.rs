// GOAL
//   Get the value out of an `Option` in three ways.
//
// DO
//   1. Finish `greeting(name)` with `match`: "Hello, Ann!" for Some("Ann"), and "Hello, whoever
//      you are!" for None.
//   2. Finish `to_pay(cents, voucher)` with `unwrap_or`: the price minus the voucher, or the whole
//      price if there's no voucher.
//   3. Finish `both(a, b)` with `let ... else`: Some with the sum, or None if one of them is None.
//
// RULES
//   - Leave `main` and the first lines of the functions as they are.
//
// PRINTS, when it's right
//   Hello, Ann! Hello, whoever you are!
//   700 1200
//   Some(3) None
//
// `rbe` also calls your functions with other values than `main` does.

fn greeting(name: Option<&str>) -> String {
    String::new()
}

// With `unwrap_or`: the price minus the voucher, if there is one.
fn to_pay(cents: i32, voucher: Option<i32>) -> i32 {
    0
}

// With `let ... else`: the sum of both, or None if one of them is missing.
fn both(a: Option<i32>, b: Option<i32>) -> Option<i32> {
    None
}

fn main() {
    println!("{} {}", greeting(Some("Ann")), greeting(None));
    println!("{} {}", to_pay(1200, Some(500)), to_pay(1200, None));
    println!("{:?} {:?}", both(Some(1), Some(2)), both(Some(1), None));
}
