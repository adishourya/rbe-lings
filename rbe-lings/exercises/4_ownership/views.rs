// GOAL
//   Use slices to work with parts of a text and of a list, without copying them. The dates look
//   like "2026-12-24".
//
// DO
//   1. Finish `year(date)`: return the first four characters, as a `&str`.
//   2. Write `month(date)`: return the two digits of the month, as a `&str`.
//   3. Write `is_december(date)`: return a bool, whether the month is "12". Use `month`.
//   4. Write `highest(amounts)`: it takes a `&[i32]` and returns the highest number, an i32. The
//      list is never empty, but all its numbers may be below zero.
//
// RULES
//   - Leave `main` as it is, and copy no text.
//
// PRINTS, when it's right
//   2026 12 true
//   2350 999
//
// `rbe` also calls your functions with other values than `main` does.

fn year(date: &str) -> &str {
    date
}

fn main() {
    let date = String::from("2026-12-24");
    println!("{} {} {}", year(&date), month(&date), is_december(&date));

    let week = [350, 0, 1200, 480, 2350, 999, 0];
    println!("{} {}", highest(&week), highest(&week[5..]));
}
