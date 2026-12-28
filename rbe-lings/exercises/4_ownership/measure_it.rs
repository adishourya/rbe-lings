// A String is in two parts: the variable itself, and its letters on the heap. Measure both.
//
// TODO:
// - `variable(text)`: how many bytes the variable takes. `size_of_val` measures what a reference
//   points to. Careful: `text` is a reference already.
// - `on_heap(text)`: how many bytes it has on the heap. That's its room, `capacity()`.
// - In `main`, prove the last line: a String is as big as three addresses. Compare the
//   `size_of::<...>()` of a `String` and of a `&String`. Don't write any number of bytes yourself.

fn variable(text: &String) -> usize {
    0
}

fn on_heap(text: &String) -> usize {
    0
}

fn main() {
    let short = String::from("Tea");
    let long = "Tea ".repeat(250);
    println!("Short: {} and {}", variable(&short), on_heap(&short));
    println!("Long: {} and {}", variable(&long), on_heap(&long));
    println!("Three addresses: {}", "?");
}
