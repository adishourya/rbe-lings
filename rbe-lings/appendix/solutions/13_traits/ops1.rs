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

impl ops::Sub for Vec2 {
    type Output = Vec2;

    fn sub(self, rhs: Vec2) -> Vec2 {
        Vec2 {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

// The right-hand side doesn't have to be `Self`: `Mul<f64>` makes `v * 2.0` work...
impl ops::Mul<f64> for Vec2 {
    type Output = Vec2;

    fn mul(self, k: f64) -> Vec2 {
        Vec2 {
            x: self.x * k,
            y: self.y * k,
        }
    }
}

// ...and `2.0 * v` is a *different* impl: the left operand is the `Self` type, here `f64`.
impl ops::Mul<Vec2> for f64 {
    type Output = Vec2;

    fn mul(self, v: Vec2) -> Vec2 {
        v * self
    }
}

// Unary minus.
impl ops::Neg for Vec2 {
    type Output = Vec2;

    fn neg(self) -> Vec2 {
        Vec2 {
            x: -self.x,
            y: -self.y,
        }
    }
}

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
