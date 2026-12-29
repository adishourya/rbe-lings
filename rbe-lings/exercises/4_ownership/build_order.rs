// GOAL
//   Build texts piece by piece.
//
// DO
//   1. Finish `order(cups, cakes)`: it gives back a text like "2 x tea, 1 x cake". If `cakes` is
//      0, it's only "2 x tea".
//   2. Finish `stars(n)`: it gives back a text of `n` stars. stars(3) is "***", and stars(0) is an
//      empty text.
//
// RULES
//   - Leave `main` as it is.
//
// PRINTS, when it's right
//   2 x tea, 1 x cake
//   2 x tea
//   ***
//
// `rbe` also calls your functions with other values than `main` does.

fn order(cups: i32, cakes: i32) -> String {
    let mut text = format!("{cups} x tea");
    // TODO: add the cake, but only if there is any.
    text
}

fn stars(n: i32) -> String {
    let mut text = String::new(); // an empty one
    // TODO
    text
}

fn main() {
    println!("{}", order(2, 1));
    println!("{}", order(2, 0));
    println!("{}", stars(3));
}
