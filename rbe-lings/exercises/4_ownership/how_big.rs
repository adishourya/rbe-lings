// How many bytes does each of these take? An address takes 8.
// TODO: replace each blank with the number you expect, not with a calculation.

fn main() {
    println!("&i32: {}", __); // one number, lent
    println!("&[i32]: {}", __); // a view of any number of i32
    println!("[i32; 7]: {}", __); // seven numbers, not lent
    println!("&[i32; 7]: {}", __); // those seven, lent. How many there are is part of the type
    println!("String: {}", __); // the variable, without the letters on the heap
    println!("&String: {}", __);
    println!("&str: {}", __);

    // let year = &date[0..4];
    // let day = &date[8..];
    println!("Letters copied for year and day: {}", __);
}
