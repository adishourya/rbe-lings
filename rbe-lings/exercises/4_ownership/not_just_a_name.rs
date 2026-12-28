// "After `let b = a;` it's the same thing, only with a new name." Prove that this is wrong, and also
// what's right about it.
//
// TODO:
// - `variable_at(text)`: the address of the variable, as a text. (`format!` and `{:p}`)
// - `letters_at(text)`: the address of its first letter.
// - In `main`, write down both addresses before the move, and compare them with those after it. Let
//   the program find out what to print: don't write true or false yourself.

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
    println!("The same variable: {}", "?");
    println!("The same letters: {}", "?");
}
