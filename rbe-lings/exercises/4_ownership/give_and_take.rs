// GOAL
//   Give a text to a function, and get it back.
//
// DO
//   1. Change `sign` so that it gives back the letter with the signature at the end, as a
//      `String`.
//   2. Change `length` so that the number it gives back is the length of the letter. Now it's
//      always 0.
//   3. In `main`, keep what `sign` gives back, and use it in the next line.
//
// RULES
//   - Both functions still take their texts away: leave the types of the parameters as they are.
//   - Don't use `clone`.
//
// PRINTS, when it's right
//   Dear Ann, see you on Sunday.
//   Yours, Ben
//   (39 bytes)
//
// `rbe` also calls your functions with other values than `main` does.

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
