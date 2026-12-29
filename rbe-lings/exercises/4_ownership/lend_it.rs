// GOAL
//   Let functions borrow your texts, so that you still have them afterwards.
//
// DO
//   1. Change the parameters of `total_length` and `louder`, so that they borrow their texts
//      (`&String`) instead of taking ownership.
//   2. Change the calls in `main` to match.
//
// RULES
//   - The functions still return the same.
//   - Leave the last `println!` as it is, and don't use `clone`.
//
// PRINTS, when it's right
//   7
//   TEA! CAKE!
//   tea and cake are still ours
//
// `rbe` also calls your functions with other values than `main` does.

fn total_length(first: String, second: String) -> usize {
    first.len() + second.len()
}

fn louder(text: String) -> String {
    let mut result = text.to_uppercase();
    result.push_str("!");
    result
}

fn main() {
    let tea = String::from("tea");
    let cake = String::from("cake");
    println!("{}", total_length(tea, cake));
    println!("{} {}", louder(tea), louder(cake));
    println!("{tea} and {cake} are still ours");
}
