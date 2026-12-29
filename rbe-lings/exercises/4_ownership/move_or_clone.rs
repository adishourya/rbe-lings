// GOAL
//   Find out from addresses whether a text was moved or cloned. If you print it, it looks the same
//   in both cases.
//
// DO
//   1. Finish `evidence(text)`: return two addresses as texts. First the variable address of the
//      String that `text` points to, then its data address.
//   2. Finish `what_happened(before, after)`. It gets two such pairs. Return "nothing" if both
//      addresses are the same, "moved" if only the variable address is different, and "cloned" if
//      the data address is different.
//
// RULES
//   - Leave `main` as it is.
//
// PRINTS, when it's right
//   nothing
//   cloned
//   moved
//
// `rbe` also calls your functions with other values than `main` does.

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
