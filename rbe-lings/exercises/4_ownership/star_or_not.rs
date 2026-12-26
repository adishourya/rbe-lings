// None of these compiles yet.
// TODO: repair each function by adding or removing a `*` or a `&`, and nothing else.

fn add_tip(bill: &mut i32, tip: &i32) {
    bill += tip;
}

fn clear(bill: &mut i32) {
    bill = 0;
}

fn is_free(cents: &i32) -> bool {
    cents == 0
}

fn same_price(first: &i32, second: &i32) -> bool {
    *first == second
}

fn first_price(prices: &(i32, i32)) -> i32 {
    &prices.0
}

fn main() {
    let mut bill = 1250;
    add_tip(&mut bill, &100);
    println!("{bill} {}", is_free(&bill));
    clear(&mut bill);
    println!("{bill} {}", is_free(&bill));
    println!("{} {}", same_price(&350, &350), first_price(&(350, 405)));
}
