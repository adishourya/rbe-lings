// GOAL
//   Make an enum, and use `match` on it.
//
// DO
//   1. Make an enum `Size` with `Small`, `Medium` and `Large`.
//   2. Write `cents(size)`: it takes a `Size` and gives back its price as an i32. Small is 250,
//      Medium 300 and Large 350.
//   3. Write `bigger(size)`: it takes a `Size` and gives back the next larger one. Large stays
//      Large.
//
// RULES
//   - Leave `main` as it is.
//
// PRINTS, when it's right
//   300
//   350
//   350
//
// `rbe` also calls your functions with other values than `main` does.

fn main() {
    println!("{}", cents(Size::Medium));
    println!("{}", cents(bigger(Size::Medium)));
    println!("{}", cents(bigger(Size::Large)));
}
