// TODO: make it compile without `clone`. Change `sign` so that it gives the text back, and `main`
// so that it uses what comes back. `length` should give back both the text and its length.

fn sign(mut letter: String, name: String) {
    letter.push_str("\nYours, ");
    letter.push_str(&name); // you'll see what the & does on the next page
}

fn length(letter: String) -> (String, usize) {
    let n = letter.len();
    (letter, 0)
}

fn main() {
    let letter = String::from("Dear Ann, see you on Sunday.");
    sign(letter, String::from("Ben"));
    let (letter, n) = length(letter);
    println!("{letter}");
    println!("({n} bytes)");
}
