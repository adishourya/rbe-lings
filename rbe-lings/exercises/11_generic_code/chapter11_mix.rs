// GOAL
//   Make a ranking for anything: names with points, or dishes with votes.
//
// DO
//   1. Make a struct `Ranking<T>` that keeps pairs of an item and its points (i32), and write
//      `Ranking::new()`, which gives back an empty one.
//   2. Write the method `add(item, points)`: it adds the item at the end. If an equal item is
//      there already, it adds the points to that one instead.
//   3. Write the method `best()`: it gives back an Option with a reference to the item with the
//      most points, or None if there are no items. If several have the most, it's the one that
//      came first.
//   4. Implement `Display`: one line for each item, in the order they came, like "milk (5)". The
//      best one has a star at the end, like "tea (7) *". Every line ends with a line break.
//
// RULES
//   - Use separate `impl` blocks, so that each one asks only for the bounds it needs. `Display`
//     needs `best` as well. (`rbe` doesn't check this one.)
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   Some("tea")
//   tea (7) *
//   milk (5)
//
// `rbe` also runs the tests at the bottom of this file.

use std::fmt::Display;

fn main() {
    let mut drinks = Ranking::new();
    drinks.add("tea", 4);
    drinks.add("milk", 5);
    drinks.add("tea", 3);
    println!("{:?}\n{drinks}", drinks.best());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let mut r = Ranking::new();
        assert_eq!(r.best(), None);
        r.add("tea", 4);
        r.add("milk", 5);
        r.add("juice", 5);
        assert_eq!(r.best(), Some(&"milk"));
        r.add("tea", 3);
        assert_eq!(r.best(), Some(&"tea"));
        assert_eq!(r.to_string(), "tea (7) *\nmilk (5)\njuice (5)\n");
    }
}
