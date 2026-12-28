// An array of numbers has nothing on the heap: the numbers are in the variable itself. So what does
// `let copy = week;` do to them?
//
// TODO: collect the evidence in `main`. Don't use `clone`, and let the program find out: don't write
// true or false yourself.
// - Is the first number of `copy` in the same place as the first number of `week`? (`&week[0]`)
// - Is the first letter of `mine` in the same place as the first letter of `order`?
// - Change `copy[0]` to 0, and print both first numbers.

fn main() {
    let week = [350, 0, 1200, 480, 999];
    let copy = week;
    println!("Array, the same place: {}", "?");
    println!("{} {}", week[0], copy[0]);

    let order = String::from("Tea");
    let mine = order;
    println!("{mine}, the same place: {}", "?");
}
