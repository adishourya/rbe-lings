fn main() {
    println!("&String: {}", 8);
    println!("&str: {}", 16);
    println!("&[i32]: {}", 16); // a view of any number of i32
    println!("[i32; 7]: {}", 28); // seven numbers, not lent
    println!("&[i32; 7]: {}", 8); // those seven, lent. How many there are is part of the type

    // `date` is the String "2026-12-24".
    // let month = &date[5..7];
    println!("Length in month: {}", 2);
    println!("Letters copied for month: {}", 0);
    // let all = &date[..];
    println!("Bytes in all: {}", 16); // the variable
}
