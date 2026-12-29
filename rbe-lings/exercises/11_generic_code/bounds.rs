// GOAL
//   Tell the compiler what a type must be able to do, with bounds.
//
// DO
//   1. Add the bounds that `unique` needs to its first line. Its body is right.
//   2. Add the bounds that `between` needs to its first line. Its body is right too.
//   3. Write `total(list)`: it takes a slice, and gives back the sum of all items as an f64. It
//      works for every type that can be copied and turned into an f64 (`Into<f64>`: i32, f32, u8
//      and others).
//
// RULES
//   - Leave the bodies of `unique` and `between`, `main` and the tests as they are.
//   - Add no more bounds than each function needs. (`rbe` doesn't check this one.)
//
// PRINTS, when it's right
//   ["a", "b"]
//   3 is between 1 and 5
//   3.5
//
// `rbe` also runs the tests at the bottom of this file.

use std::collections::HashMap;
use std::fmt::Display;
use std::hash::Hash;

/// The items without repeats, in the order they came.
fn unique<T>(items: &[T]) -> Vec<T> {
    let mut seen = HashMap::new();
    let mut result = Vec::new();
    for item in items {
        if !seen.contains_key(item) {
            seen.insert(item, true);
            result.push(item.clone());
        }
    }
    result
}

/// "3 is between 1 and 5"
fn between<T>(low: T, x: T, high: T) -> String {
    if low <= x && x <= high {
        format!("{x} is between {low} and {high}")
    } else {
        format!("{x} is outside")
    }
}

fn main() {
    println!("{:?}", unique(&["a", "b", "a"]));
    println!("{}", between(1, 3, 5));
    println!("{}", total(&[1.5_f32, 2.0]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(unique(&[3, 1, 3, 2, 1]), vec![3, 1, 2]);
        assert_eq!(between('a', 'c', 'z'), "c is between a and z");
        assert_eq!(between(1, 9, 5), "9 is outside");
        assert_eq!(total(&[1.5_f32, 2.0]), 3.5);
        assert_eq!(total(&[1_i32, 2, 3]), 6.0);
    }
}
