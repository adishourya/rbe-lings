// GOAL
//   `let s = r;` copies a reference. Show with addresses what's copied, and what isn't.
//
// DO
//   1. Replace the first "?" by a comparison: is the address stored in `r` the same as the address
//      stored in `s`?
//   2. Replace the second "?" by a comparison: is the address stored in `r` the place where
//      `order` lives?
//   3. Replace the third "?" by a comparison: is the place where the variable `r` lives the same
//      as the place where the variable `s` lives?
//
// RULES
//   - Make a text of each address with `format!`, and compare two of them with `==`, like this:
//     `format!(...) == format!(...)`.
//   - The program has to find the answers: the words `true` and `false` may not be in your code.
//   - Write the comparisons right here in `main`. In a function of your own, `&r` would be the
//     place of its parameter, not of `r`.
//
// Two addresses belong to every reference `r`:
//     format!("{:p}", r)     the address stored in r: where the thing it points to lives
//     format!("{:p}", &r)    the place where the variable r itself lives
//
// PRINTS, when it's right
//   Tea Tea
//   r and s store the same address: true
//   The address in r is where order lives: true
//   r and s live in the same place: false

fn main() {
    let order = String::from("Tea");
    let r = &order;
    let s = r;
    println!("{r} {s}");
    println!("r and s store the same address: {}", "?");
    println!("The address in r is where order lives: {}", "?");
    println!("r and s live in the same place: {}", "?");
}
