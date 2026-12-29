// GOAL
//   Somebody says: "After `let b = a;` it's the same thing with a new name." Show with addresses
//   what's wrong about that, and what's right.
//
// DO
//   1. Finish `variable_at(text)`: give back the address of the String variable itself, as a text.
//      (`format!` with `{:p}`)
//   2. Finish `letters_at(text)`: give back the address of its first letter, as a text.
//      (`as_ptr()` gives you that address.)
//   3. In `main`, before the move, keep the results of `variable_at(&a)` and `letters_at(&a)` in
//      two variables.
//   4. Replace the first "?" by a comparison with `==`: the address of `a` from before, and
//      `variable_at(&b)`.
//   5. Replace the second "?" by a comparison with `==`: the address of the letters from before,
//      and `letters_at(&b)`.
//
// RULES
//   - The program has to find the answers: the words `true` and `false` may not be in your code.
//   - Leave `let b = a;` and the labels as they are.
//
// PRINTS, when it's right
//   Hello!
//   a and b live in the same place: false
//   Their letters are in the same place: true
//
// `rbe` also calls your functions with other values than `main` does.

fn variable_at(text: &String) -> String {
    String::new()
}

fn letters_at(text: &String) -> String {
    String::new()
}

fn main() {
    let a = String::from("Hello!");
    // write down the evidence here

    let b = a;
    println!("{b}");
    println!("a and b live in the same place: {}", "?");
    println!("Their letters are in the same place: {}", "?");
}
