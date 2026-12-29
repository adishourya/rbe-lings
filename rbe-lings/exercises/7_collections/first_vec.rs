// GOAL
//   Fill a `Vec`, and look things up in one.
//
// DO
//   1. Finish `evens(n)`: give back a Vec with the even numbers from 2 up to and including `n`. If
//      there are none, it's empty.
//   2. Repair `at(list, position)`: give back the item at this position (counted from 0), or 0 if
//      there's no such position. Use `get`.
//   3. Write `without_zeros(list)`: it takes a `&[i32]` and gives back a new `Vec<i32>` with
//      everything that isn't 0, in the same order.
//
// RULES
//   - Leave `main` as it is.
//
// PRINTS, when it's right
//   [2, 4, 6, 8]
//   6 0
//   [350, 1200]
//
// `rbe` also calls your functions with other values than `main` does.

fn evens(n: i32) -> Vec<i32> {
    let mut list = Vec::new();
    list
}

fn at(list: &[i32], position: usize) -> i32 {
    list[position]
}

fn main() {
    println!("{:?}", evens(9));
    println!("{} {}", at(&[5, 6], 1), at(&[5, 6], 9));
    println!("{:?}", without_zeros(&[350, 0, 1200, 0]));
}
