// GOAL
//   Write functions that work for more than one type.
//
// DO
//   1. Change the first line of `smallest(list)`, so that it works for a list of anything that can
//      be compared with `<`, not only i32.
//   2. Write `count(list, wanted)`: it takes a slice and a reference to an item, and gives back
//      how often that item is in the list, as a usize. It works for every type that has `==`.
//   3. Write `list_all(items)`: it takes a slice, and gives back a String with all items and ", "
//      between them, like "a, b, c". It works for every type that can be printed with `{}`.
//
// RULES
//   - Leave the body of `smallest`, `main` and the tests as they are.
//
// PRINTS, when it's right
//   Some(1) Some("a")
//   2
//   1.5, 2.5
//
// `rbe` also runs the tests at the bottom of this file.

use std::fmt::Display;

fn smallest(list: &[i32]) -> Option<&i32> {
    let mut best = list.first()?;
    for item in list {
        if item < best {
            best = item;
        }
    }
    Some(best)
}

fn main() {
    println!("{:?} {:?}", smallest(&[3, 1, 2]), smallest(&["b", "a"]));
    println!("{}", count(&['a', 'b', 'a'], &'a'));
    println!("{}", list_all(&[1.5, 2.5]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(smallest(&[3, 1, 2]), Some(&1));
        assert_eq!(smallest(&["b", "a"]), Some(&"a"));
        assert_eq!(count(&['a', 'b', 'a'], &'a'), 2);
        assert_eq!(count(&[1, 2], &3), 0);
        assert_eq!(list_all(&["x", "y"]), "x, y");
        assert_eq!(list_all(&[7]), "7");
    }
}
