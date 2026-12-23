// TODO: three functions that should give something back, and don't. Read the first error, fix it,
// and submit again.

fn double(cents: i32) -> i32 {
    cents * 2;
}

fn after_discount(cents: i32, percent: i32) -> i32 {
    let discount = cents * percent / 100;
    println!("You save {discount} cents");
}

fn to_cents(euros: i32) {
    euros * 100
}

fn main() {
    println!("{}", double(350));
    println!("{}", after_discount(1000, 15));
    println!("{}", to_cents(12));
}
