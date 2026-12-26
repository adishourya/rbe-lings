// How many bytes? Think of what's in it: a number, an address, or several of them.
// TODO: replace each blank with the number you expect, not with a calculation.

fn main() {
    println!("i32: {}", __);
    println!("&i32: {}", __);
    println!("String with 3 letters: {}", __); // the variable, without the heap
    println!("String with 1000 letters: {}", __); // the same question
    println!("&String: {}", __);

    // `long` is a String with 1000 letters.
    // let r = &long;
    println!("Copied for r: {}", __);
    // let s = r;
    println!("Copied for s: {}", __);
    // let copy = long.clone();
    println!("Copied on the heap: {}", __);
    // let moved = long;
    println!("Copied for moved: {}", __);
}
