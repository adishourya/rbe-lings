// GOAL
//   Find out from data addresses whether a text is a slice of another one, or a copy.
//
// DO
//   1. Finish `starts_at(whole, part)`: return how many bytes after the start of `whole` the
//      `part` begins. You can rely on `part` being a slice of `whole`.
//   2. Finish `is_inside(whole, part)`: return whether all of `part` is within `whole` in memory.
//      It must not begin before `whole` begins, and must not end after `whole` ends.
//
// RULES
//   - Use `address(text)`, which is given: it returns the data address of `text`, as a number you
//     can calculate with.
//   - Compare addresses, not letters. The words `true` and `false` may not be in your code.
//   - Leave `main` and `address` as they are.
//
// PRINTS, when it's right
//   12 starts at 5
//   The slice is inside: true
//   The copy is inside: false
//
// `rbe` also calls your functions with other values than `main` does.

fn address(text: &str) -> usize {
    text.as_ptr().addr()
}

fn starts_at(whole: &str, part: &str) -> usize {
    0
}

fn is_inside(whole: &str, part: &str) -> bool {
    whole == part
}

fn main() {
    let date = String::from("2026-12-24");
    let month = &date[5..7];
    let copy = String::from(month);
    println!("{month} starts at {}", starts_at(&date, month));
    println!("The slice is inside: {}", is_inside(&date, month));
    println!("The copy is inside: {}", is_inside(&date, &copy));
}
