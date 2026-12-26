// How many bytes does each of these take? A view of a part needs more than an address.
// TODO: replace each blank with the number you expect, not with a calculation.

fn main() {
    println!("&String: {}", __);
    println!("&str: {}", __);
    println!("&[i32]: {}", __); // a view of any number of i32
    println!("[i32; 7]: {}", __); // seven numbers, not lent
    println!("&[i32; 7]: {}", __); // those seven, lent. How many there are is part of the type

    // `date` is the String "2026-12-24".
    // let month = &date[5..7];
    println!("Length in month: {}", __);
    println!("Letters copied for month: {}", __);
    // let all = &date[..];
    println!("Bytes in all: {}", __); // the variable
}
