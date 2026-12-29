// GOAL
//   Somebody says: "After `let b = a;` it's the same variable with a new name." Show with
//   addresses what's wrong about that, and what's right.
//
// DO
//   1. Finish `variable_at(text)`: return the variable address of the String that `text` points
//      to, as a text. (`format!` with `{:p}`)
//   2. Finish `letters_at(text)`: return the data address of that String, as a text. That's where
//      its letters are, and `as_ptr()` gives it to you.
//   3. In `main`, before the move, keep the results of `variable_at(&a)` and `letters_at(&a)` in
//      two variables.
//   4. Replace the first "?" by a comparison with `==`: the variable address of `a` from before
//      the move, and `variable_at(&b)`.
//   5. Replace the second "?" by a comparison with `==`: the data address of `a` from before the
//      move, and `letters_at(&b)`.
//
// RULES
//   - The program has to find the answers: the words `true` and `false` may not be in your code.
//   - Leave `let b = a;` and the labels as they are.
//
// PRINTS, when it's right
//   Hello!
//   a and b have the same variable address: false
//   a and b have the same data address: true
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
    // step 3: keep both addresses here

    let b = a;
    println!("{b}");
    println!("a and b have the same variable address: {}", "?");
    println!("a and b have the same data address: {}", "?");
}
