// Is a part really a view into the text, or a copy of it? The addresses know.
//
// `address(text)` is given: where the first letter is, as a number you can calculate with.
//
// TODO:
// - `starts_at(whole, part)`: how many bytes after the start of `whole` does `part` begin?
// - `is_inside(whole, part)`: is `part` a view into `whole`? It must not begin before `whole` does, and
//   must not end after it.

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
    println!("The view is inside: {}", is_inside(&date, month));
    println!("The copy is inside: {}", is_inside(&date, &copy));
}
