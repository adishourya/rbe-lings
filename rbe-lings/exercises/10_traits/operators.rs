use std::ops::{Add, Mul, Sub};

/// A step on a map, or a place.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

// TODO: `+` and `-` for two points, and `*` for a point and an i32: `impl Mul<i32> for Point`.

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
