fn main() {
    println!("&i32: {}", 8); // one number, lent
    println!("&[i32]: {}", 16); // a view of any number of i32
    println!("[i32; 7]: {}", 28); // seven numbers, not lent
    println!("&[i32; 7]: {}", 8); // those seven, lent. How many there are is part of the type
    println!("String: {}", 24); // the variable, without the letters on the heap
    println!("&String: {}", 8);
    println!("&str: {}", 16);

    // let year = &date[0..4];
    // let day = &date[8..];
    println!("Letters copied for year and day: {}", 0);
}
