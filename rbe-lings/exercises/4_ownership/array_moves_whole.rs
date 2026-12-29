// GOAL
//   Compare what `=` does to an array of numbers and to a String. The array has nothing on the
//   heap: its numbers are in the variable itself.
//
// DO
//   1. Replace the first "?" by a comparison: is the address of `week[0]` the same as that of
//      `copy[0]`? Make a text of each address, with `format!("{:p}", &week[0])`, and compare them
//      with `==`.
//   2. Set `copy[0]` to 0 before the line that prints both first numbers.
//   3. Before `order` moves, keep the address of its first letter (`as_ptr()`) in a variable, as a
//      text.
//   4. Replace the second "?" by a comparison of that text with the address of the first letter of
//      `mine`.
//
// RULES
//   - Keep the lines `let copy = week;` and `let mine = order;`. You may only add a `mut` to
//     `copy`.
//   - The program has to find the answers: the words `true` and `false` may not be in your code.
//     Don't use `clone`.
//
// PRINTS, when it's right
//   The numbers of week and copy are in the same place: false
//   week starts with 350, copy with 0
//   Tea: the letters of order and mine are in the same place: true

fn main() {
    let week = [350, 0, 1200, 480, 999];
    let copy = week;
    println!(
        "The numbers of week and copy are in the same place: {}",
        "?"
    );
    println!("week starts with {}, copy with {}", week[0], copy[0]);

    let order = String::from("Tea");
    let mine = order;
    println!(
        "{mine}: the letters of order and mine are in the same place: {}",
        "?"
    );
}
