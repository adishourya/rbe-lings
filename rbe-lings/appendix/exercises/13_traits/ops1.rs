// Practises: operator overloading through the traits in `std::ops`.
// RBE: Traits → Operator Overloading

use std::ops;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Vec2 {
    x: f64,
    y: f64,
}

// `a + b` is sugar for `ops::Add::add(a, b)`.
impl ops::Add for Vec2 {
    type Output = Vec2;

    fn add(self, rhs: Vec2) -> Vec2 {
        Vec2 {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

// TODO: implement these, following the `Add` example above:
//   - `Sub` so that `a - b` works,
//   - `Mul<f64>` so that `v * 2.0` scales a vector,
//   - `2.0 * v` too (which type is on the left there?),
//   - `Neg` so that `-v` works.

fn main() {
    let a = Vec2 { x: 1.0, y: 2.0 };
    let b = Vec2 { x: 0.5, y: -1.0 };
    println!("{:?}", a + b * 2.0 - -a);
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: Vec2 = Vec2 { x: 1.0, y: 2.0 };
    const B: Vec2 = Vec2 { x: 3.0, y: -1.0 };

    #[test]
    fn add_sub() {
        assert_eq!(A + B, Vec2 { x: 4.0, y: 1.0 });
        assert_eq!(A - B, Vec2 { x: -2.0, y: 3.0 });
    }

    #[test]
    fn scale() {
        assert_eq!(A * 3.0, Vec2 { x: 3.0, y: 6.0 });
        assert_eq!(0.5 * B, Vec2 { x: 1.5, y: -0.5 });
    }

    #[test]
    fn negate() {
        assert_eq!(-A, Vec2 { x: -1.0, y: -2.0 });
        assert_eq!(A + -A, Vec2 { x: 0.0, y: 0.0 });
    }
}
