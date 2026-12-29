// GOAL
//   Show by measuring that a view of a part is an address and a length.
//
// DO
//   1. Finish `text_view(part)`: give back two numbers. First how many bytes the view itself takes
//      (`size_of::<&str>()`), then how many its letters take (`size_of_val(part)`).
//   2. Finish `number_view(part)`: the same two numbers for a view of i32 numbers, whose type is
//      `&[i32]`.
//   3. In `main`, replace the first "?" by a comparison with `==`: is the size of a `&str` the
//      size of a `&String` (one address) plus the size of a `usize` (one length)?
//   4. Replace the second "?" by a comparison with `==`: is the size of a `&[i32; 7]` the size of
//      a `&String`? (It needs no length, because the 7 is part of its type.)
//
// RULES
//   - Measure all sizes with `size_of`. The number 16 and the word `true` may not be in your code.
//   - Change nothing else in `main`.
//
// PRINTS, when it's right
//   Year: 16 bytes for the view, 4 for its letters
//   Date: 16 bytes for the view, 10 for its letters
//   Weekend: 16 bytes for the view, 8 for its numbers
//   A &str is as big as an address and a length: true
//   A &[i32; 7] is as big as one address: true
//
// `rbe` also calls your functions with other values than `main` does.

fn text_view(part: &str) -> (usize, usize) {
    (0, 0)
}

fn number_view(part: &[i32]) -> (usize, usize) {
    (0, 0)
}

fn main() {
    let date = String::from("2026-12-24");
    let (view, letters) = text_view(&date[0..4]);
    println!("Year: {view} bytes for the view, {letters} for its letters");
    let (view, letters) = text_view(&date);
    println!("Date: {view} bytes for the view, {letters} for its letters");

    let week = [350, 0, 1200, 480, 2350, 999, 0];
    let (view, numbers) = number_view(&week[5..]);
    println!("Weekend: {view} bytes for the view, {numbers} for its numbers");

    println!("A &str is as big as an address and a length: {}", "?");
    println!("A &[i32; 7] is as big as one address: {}", "?");
}
