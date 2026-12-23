// TODO: `total_length` and `louder` take their texts away for no good reason. Let them borrow
// instead, and change the calls in `main` as well. Don't use `clone`.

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
