// GOAL
//   Turn text into numbers, and say what's wrong if that fails.
//
// DO
//   1. Finish `cents(text)`: Ok with the number in the text. Spaces around it are fine. If it
//      isn't a number, give back an Err with the text in quotes: "abc" isn't an amount
//   2. Write `add(a, b)`: it takes two `&str` and gives back a `Result<i32, String>`. That's Ok
//      with the sum, or the error of the first one that's wrong. Use `cents`.
//   3. Write `to_u8(n)`: it takes an i32 and gives back an `Option<u8>`. That's Some if the number
//      fits in a u8, and None if it doesn't.
//
// RULES
//   - Leave `main` as it is.
//
// PRINTS, when it's right
//   Ok(350) Err("\"abc\" isn't an amount")
//   Ok(3) Err("\"x\" isn't an amount")
//   Some(200) None
//
// `rbe` also calls your functions with other values than `main` does.

fn cents(text: &str) -> Result<i32, String> {
    Ok(0)
}

fn main() {
    println!("{:?} {:?}", cents(" 350 "), cents("abc"));
    println!("{:?} {:?}", add("1", "2"), add("1", "x"));
    println!("{:?} {:?}", to_u8(200), to_u8(300));
}
