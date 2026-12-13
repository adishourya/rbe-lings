// Practises: associated functions (`Type::new`), methods taking `&self`, `&mut self` and `self`.
// RBE: Functions → Methods
//
// TODO: fill in the `todo!()`s, then fix `moved_square`, which doesn't compile.

#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

impl Point {
    // An associated function: no `self`, called as `Point::origin()`.
    fn origin() -> Point {
        todo!()
    }

    fn new(x: f64, y: f64) -> Point {
        todo!()
    }
}

#[derive(Debug, PartialEq)]
struct Rectangle {
    p1: Point,
    p2: Point,
}

impl Rectangle {
    // `&self` is sugar for `self: &Self`.
    fn area(&self) -> f64 {
        let Point { x: x1, y: y1 } = self.p1;
        let Point { x: x2, y: y2 } = self.p2;
        ((x1 - x2) * (y1 - y2)).abs()
    }

    fn perimeter(&self) -> f64 {
        // Twice the width plus twice the height. `f64::abs` drops the sign.
        todo!()
    }

    // `&mut self` borrows the caller mutably: move both corners by (x, y).
    fn translate(&mut self, x: f64, y: f64) {
        todo!()
    }
}

// Owns two heap-allocated integers.
struct Pair(Box<i32>, Box<i32>);

impl Pair {
    // `self` (by value) consumes the caller: after `pair.destroy()`, `pair` is gone.
    fn destroy(self) -> i32 {
        let Pair(first, second) = self;
        *first + *second
    }
}

fn moved_square() -> Rectangle {
    let square = Rectangle {
        p1: Point::origin(),
        p2: Point::new(1.0, 1.0),
    };
    square.translate(1.0, 1.0);
    square
}

fn main() {
    let rect = Rectangle {
        p1: Point::origin(),
        p2: Point::new(3.0, 4.0),
    };
    println!("area {}, perimeter {}", rect.area(), rect.perimeter());
    println!("{:?}", moved_square());
    let pair = Pair(Box::new(1), Box::new(2));
    println!("pair sums to {}", pair.destroy());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructors() {
        assert_eq!(Point::origin(), Point { x: 0.0, y: 0.0 });
        assert_eq!(Point::new(1.5, -2.0), Point { x: 1.5, y: -2.0 });
    }

    #[test]
    fn measures() {
        let rect = Rectangle {
            p1: Point::new(3.0, 4.0),
            p2: Point::origin(),
        };
        assert_eq!(rect.area(), 12.0);
        assert_eq!(rect.perimeter(), 14.0);
    }

    #[test]
    fn moves() {
        assert_eq!(
            moved_square(),
            Rectangle {
                p1: Point::new(1.0, 1.0),
                p2: Point::new(2.0, 2.0),
            }
        );
    }

    #[test]
    fn destroys() {
        assert_eq!(Pair(Box::new(20), Box::new(22)).destroy(), 42);
    }
}
