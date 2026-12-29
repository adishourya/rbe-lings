// GOAL
//   Compare what `=` does to an array of numbers and to a String. An array has no data address:
//   its numbers are in the variable itself. A String has one: its letters are on the heap.
//
// DO
//   1. Replace the first "?" by a comparison: is the address of `week[0]` the same as that of
//      `copy[0]`? Make a text of each address, with `format!("{:p}", &week[0])`, and compare them
//      with `==`.
//   2. Set `copy[0]` to 0 before the line that prints both first numbers.
//   3. Before `order` moves, keep its data address (`as_ptr()`) in a variable, as a text.
//   4. Replace the second "?" by a comparison of that text with the data address of `mine`.
//
// RULES
//   - Keep the lines `let copy = week;` and `let mine = order;`. You may only add a `mut` to
//     `copy`.
//   - The program has to find the answers: the words `true` and `false` may not be in your code.
//     Don't use `clone`.
//
// PRINTS, when it's right
//   week[0] and copy[0] have the same address: false
//   week starts with 350, copy with 0
//   Tea: order and mine have the same data address: true

fn main() {
    let week = [350, 0, 1200, 480, 999];
    let copy = week;
    println!("week[0] and copy[0] have the same address: {}", "?");
    println!("week starts with {}, copy with {}", week[0], copy[0]);

    let order = String::from("Tea");
    let mine = order;
    println!("{mine}: order and mine have the same data address: {}", "?");
}
