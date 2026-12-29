// GOAL
//   Write closures that get something, that use a variable from outside, and that change one.
//
// DO
//   1. Repair the closure in `sorted_by_price`, so that it sorts by price, the cheapest first. Now
//      it sorts by name.
//   2. Finish `closest_to(numbers, wanted)`: sort the numbers by their distance to `wanted`, the
//      closest first, and give them back. The closure uses `wanted`. (`.abs()` drops a minus
//      sign.)
//   3. In `cups`, make a closure `buy` without parameters. If `money` is enough for one more cup,
//      it takes `price` off `money`, adds 1 to `cups`, and gives back true. Otherwise it changes
//      nothing and gives back false.
//   4. In `cups`, call `buy` until it gives back false: `while buy() {}`.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   [("tea", 350), ("cake", 405)]
//   [5, 9, 1] 3
//
// `rbe` also runs the tests at the bottom of this file.

fn sorted_by_price(mut items: Vec<(&str, i32)>) -> Vec<(&str, i32)> {
    // Cheapest first.
    items.sort_by_key(|item| item.0);
    items
}

fn closest_to(mut numbers: Vec<i32>, wanted: i32) -> Vec<i32> {
    // The closest to `wanted` first. The closure can use `wanted`. `.abs()` drops a minus sign.
    numbers
}

/// How many cups until the money is gone? Each call of `buy` takes one cup's price off `money`.
fn cups(mut money: i32, price: i32) -> i32 {
    let mut cups = 0;
    // TODO: a closure `buy` that changes both `money` and `cups`, and gives back whether there's
    // enough for one more. while buy() {}
    cups
}

fn main() {
    println!("{:?}", sorted_by_price(vec![("cake", 405), ("tea", 350)]));
    println!("{:?} {}", closest_to(vec![1, 9, 5], 6), cups(1000, 300));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(
            sorted_by_price(vec![("cake", 405), ("tea", 350)]),
            vec![("tea", 350), ("cake", 405)]
        );
        assert_eq!(closest_to(vec![1, 9, 5], 6), vec![5, 9, 1]);
        assert_eq!(cups(1000, 300), 3);
        assert_eq!(cups(100, 300), 0);
    }
}
