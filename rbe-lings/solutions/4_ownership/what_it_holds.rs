fn main() {
    println!("i32: {}", 4);
    println!("&i32: {}", 8);
    println!("String with 3 letters: {}", 24); // the variable, without the heap
    println!("String with 1000 letters: {}", 24); // the same question
    println!("&String: {}", 8);

    // `long` is a String with 1000 letters.
    // let r = &long;
    println!("Copied for r: {}", 8);
    // let s = r;
    println!("Copied for s: {}", 8);
    // let copy = long.clone();
    println!("Copied on the heap: {}", 1000);
    // let moved = long;
    println!("Copied for moved: {}", 24);
}
