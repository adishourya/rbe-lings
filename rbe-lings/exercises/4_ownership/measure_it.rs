// GOAL
//   Measure the two parts of a String: the variable itself, and its letters on the heap.
//
// DO
//   1. Finish `variable(text)`: return how many bytes the String variable takes.
//      `size_of_val(...)` takes a reference and measures what it points to, and `text` is a
//      reference already.
//   2. Finish `on_heap(text)`: return how many bytes the String has on the heap. That's its
//      `capacity()`.
//   3. In `main`, replace "?" by a comparison with `==`: is `size_of::<String>()` three times
//      `size_of::<&String>()`?
//
// RULES
//   - Measure everything. The numbers 24 and 1000 and the word `true` may not be in your code.
//   - Change nothing else in `main`.
//
// PRINTS, when it's right
//   Short: 24 bytes in the variable, 3 on the heap
//   Long: 24 bytes in the variable, 1000 on the heap
//   A String is as big as three addresses: true
//
// `rbe` also calls your functions with other values than `main` does.

fn variable(text: &String) -> usize {
    0
}

fn on_heap(text: &String) -> usize {
    0
}

fn main() {
    let short = String::from("Tea");
    let long = "Tea ".repeat(250);
    println!(
        "Short: {} bytes in the variable, {} on the heap",
        variable(&short),
        on_heap(&short)
    );
    println!(
        "Long: {} bytes in the variable, {} on the heap",
        variable(&long),
        on_heap(&long)
    );
    println!("A String is as big as three addresses: {}", "?");
}
