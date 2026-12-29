// GOAL
//   `date[5..]` is the letters themselves, and `&date[5..]` is a slice: a reference to them.
//   Decide which one is needed where. None of the five functions compiles yet.
//
// DO
//   1. `is_tea` should return whether the name is "tea".
//   2. `same_day` should return whether two dates like "2026-12-24" have the same day of the month
//      (their last two digits).
//   3. `month_and_day` should return the part from the month on, like "12-24".
//   4. `without_first` should return a slice of all amounts but the first.
//   5. `last` should return the last amount.
//
// RULES
//   - In each function, only add or remove a `*` or a `&`, and only below its first line.
//   - Leave `main` as it is.
//
// PRINTS, when it's right
//   true false
//   true
//   12-24
//   1200
//
// `rbe` also calls your functions with other values than `main` does.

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
