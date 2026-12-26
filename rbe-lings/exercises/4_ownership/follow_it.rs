// None of these compiles yet.
// TODO: repair each function by adding or removing a `*` or a `&`, and nothing else.

fn add_tip(bill: &mut i32, tip: &i32) {
    bill += tip;
}

fn is_free(cents: &i32) -> bool {
    cents == 0
}

fn is_tea(name: &str) -> bool {
    *name == "tea"
}

// Is it the same day of the month? For dates like "2026-12-24".
fn same_day(first: &str, second: &str) -> bool {
    first[8..] == &second[8..]
}

fn month_and_day(date: &str) -> &str {
    date[5..]
}

fn main() {
    let mut bill = 1250;
    add_tip(&mut bill, &100);
    println!("{bill} {}", is_free(&bill));
    println!("{} {}", is_tea("tea"), is_tea("cake"));
    println!("{}", same_day("2026-11-24", "2026-12-24"));
    println!("{}", month_and_day("2026-12-24"));
}
