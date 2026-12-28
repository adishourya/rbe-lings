// Somebody hands you a text before and after "something" happened to it. Was it moved, or cloned? The
// letters look the same in both cases, but the addresses give it away.
//
// TODO:
// - `evidence(text)`: the address of the variable, and the address of the first letter.
// - `what_happened(before, after)`: "moved", "cloned", or "nothing" if it's the very same variable.

fn evidence(text: &String) -> (String, String) {
    (String::new(), String::new())
}

fn what_happened(before: &(String, String), after: &(String, String)) -> String {
    String::from("nothing")
}

fn main() {
    let tea = String::from("Tea");
    let first = evidence(&tea);
    println!("{}", what_happened(&first, &evidence(&tea)));

    let copy = tea.clone();
    println!("{}", what_happened(&first, &evidence(&copy)));

    let mine = tea;
    println!("{}", what_happened(&first, &evidence(&mine)));
}
