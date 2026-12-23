// TODO:
// - `cents(text)`: the number in the text. Spaces around it are fine. If it isn't a number, give
//   back an Err with a String like: "abc" isn't an amount (with the quotes around abc)
// - `add(a, b)`: both texts as numbers, added up. If one is wrong, its error.
// - `to_u8(n)`: Some if it fits in a u8, otherwise None

fn cents(text: &str) -> Result<i32, String> {
    Ok(0)
}

fn main() {
    println!("{:?} {:?}", cents(" 350 "), cents("abc"));
    println!("{:?} {:?}", add("1", "2"), add("1", "x"));
    println!("{:?} {:?}", to_u8(200), to_u8(300));
}
