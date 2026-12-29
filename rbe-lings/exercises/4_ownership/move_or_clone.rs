// GOAL
//   Find out from addresses whether a text was moved or cloned. The letters look the same in both
//   cases.
//
// DO
//   1. Finish `evidence(text)`: give back two addresses as texts. First that of the String
//      variable itself, then that of its first letter.
//   2. Finish `what_happened(before, after)`, which gets two such pairs. Give back "nothing" if
//      both addresses are the same, "moved" if only the letters are still in the same place, and
//      "cloned" if the letters are in another place.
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
