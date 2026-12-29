// GOAL
//   `let s = r;` copies a reference. Show with addresses what's the same afterwards, and what
//   isn't.
//
// DO
//   1. Replace the first "?" by a comparison: do `r` and `s` have the same data address?
//   2. Replace the second "?" by a comparison: is the data address of `r` the variable address of
//      `order`?
//   3. Replace the third "?" by a comparison: do `r` and `s` have the same variable address?
//
// RULES
//   - Make a text of each address with `format!`, and compare two of them with `==`, like this:
//     `format!(...) == format!(...)`.
//   - The program has to find the answers: the words `true` and `false` may not be in your code.
//   - Write the comparisons right here in `main`. If you pass `r` to a function of your own, its
//     parameter is a new variable, with a variable address of its own.
//
// These are the addresses you need:
//     format!("{:p}", r)         the data address of r
//     format!("{:p}", &r)        the variable address of r
//     format!("{:p}", &order)    the variable address of order
//
// PRINTS, when it's right
//   Tea Tea
//   r and s have the same data address: true
//   The data address of r is the variable address of order: true
//   r and s have the same variable address: false

fn main() {
    let order = String::from("Tea");
    let r = &order;
    let s = r;
    println!("{r} {s}");
    println!("r and s have the same data address: {}", "?");
    println!(
        "The data address of r is the variable address of order: {}",
        "?"
    );
    println!("r and s have the same variable address: {}", "?");
}
