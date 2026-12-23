use std::fmt::Display;

// A ranking for anything: names with points, dishes with votes.
//
// TODO:
// - `Ranking<T>` keeps pairs of an item and its points (i32).
// - `new()`, `add(item, points)`: if the item is there already, add the points to it.
// - `best()`: an Option with a reference to the item with the most points. On a draw, the one that
//   came first.
// - Display: one line for each, in the order they came. The best one has a star: "tea (7) *".
// Use separate `impl` blocks, so that each asks only for what it needs. (Display needs `best`, too.)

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
