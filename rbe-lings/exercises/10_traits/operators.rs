// GOAL
//   Make `+`, `-` and `*` work for your own type.
//
// DO
//   1. Implement `Add` for two points: x plus x, and y plus y.
//   2. Implement `Sub` for two points: x minus x, and y minus y.
//   3. Implement `Mul<i32>` for a point: both x and y times the number.
//
// RULES
//   - All three give back a `Point`.
//   - Leave the struct, `main` and the tests as they are.
//
// PRINTS, when it's right
//   Point { x: 6, y: 1 }
//
// `rbe` also runs the tests at the bottom of this file.

use std::ops::{Add, Mul, Sub};

/// A step on a map, or a place.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let home = Point { x: 1, y: 2 };
    let step = Point { x: 3, y: 0 };
    println!("{:?}", home + step * 2 - Point { x: 1, y: 1 });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let (a, b) = (Point { x: 1, y: 2 }, Point { x: 3, y: 5 });
        assert_eq!(a + b, Point { x: 4, y: 7 });
        assert_eq!(a - b, Point { x: -2, y: -3 });
        assert_eq!(b * 3, Point { x: 9, y: 15 });
    }
}
