// A view of a part is an address and a length. Prove it, by measuring.
//
// TODO:
// - `text_view(part)`: how many bytes the view itself takes, and how many the letters it looks at.
//   `size_of::<&str>()` measures the first, and `size_of_val(part)` the second.
// - `number_view(part)`: the same for numbers.
// - In `main`, prove the last two lines with `size_of`: a `&str` is as big as an address (`&String`)
//   and a length (`usize`) together. And a `&[i32; 7]` is only as big as an address, because 7 is part
//   of its type. Don't write any number of bytes yourself.

fn text_view(part: &str) -> (usize, usize) {
    (0, 0)
}

fn number_view(part: &[i32]) -> (usize, usize) {
    (0, 0)
}

fn main() {
    let date = String::from("2026-12-24");
    let (view, letters) = text_view(&date[0..4]);
    println!("Year: {view} and {letters}");
    let (view, letters) = text_view(&date);
    println!("Date: {view} and {letters}");

    let week = [350, 0, 1200, 480, 2350, 999, 0];
    let (view, numbers) = number_view(&week[5..]);
    println!("Weekend: {view} and {numbers}");

    println!("Address and length: {}", "?");
    println!("Only an address: {}", "?");
}
