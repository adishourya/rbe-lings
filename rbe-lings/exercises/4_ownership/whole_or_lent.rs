// `date[5..]` is the letters themselves, `&date[5..]` is a view of them.
// TODO: repair each function by adding or removing a `*` or a `&`, and nothing else.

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

fn without_first(amounts: &[i32]) -> &[i32] {
    amounts[1..]
}

fn last(amounts: &[i32]) -> i32 {
    &amounts[amounts.len() - 1]
}

fn main() {
    println!("{} {}", is_tea("tea"), is_tea("cake"));
    println!("{}", same_day("2026-11-24", "2026-12-24"));
    println!("{}", month_and_day("2026-12-24"));
    println!("{}", last(without_first(&[350, 405, 1200])));
}
