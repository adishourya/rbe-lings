fn sign(mut letter: String, name: String) -> String {
    letter.push_str("\nYours, ");
    letter.push_str(&name); // you'll see what the & does on the next page
    letter
}

fn length(letter: String) -> (String, usize) {
    let n = letter.len();
    (letter, n)
}

fn main() {
    let letter = String::from("Dear Ann, see you on Sunday.");
    let letter = sign(letter, String::from("Ben"));
    let (letter, n) = length(letter);
    println!("{letter}");
    println!("({n} bytes)");
}
