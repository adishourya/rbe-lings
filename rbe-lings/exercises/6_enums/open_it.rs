// TODO: write each function in the way its comment says.

// With `match`: "Hello, Ann!" or "Hello, whoever you are!"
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
