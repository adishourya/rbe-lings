// GOAL
//   Practise working around a trait that can't be `dyn` (`Clone`, because `clone` returns `Self`)
//   with a dyn-compatible `clone_box` method, a blanket impl that writes it once for every `Clone`
//   type, and `impl Clone for Box<dyn Shape>`.
//
//   A drawing is a `Vec<Box<dyn Shape>>`. `duplicate` wants to `.clone()` it, which needs
//   `Box<dyn Shape>: Clone`, and `trait Shape: Clone` is not allowed (try it: E0038).
//
// DO
//   1. Give `ShapeClone` a blanket impl for every `T: Shape + Clone + 'static`, so no shape has to
//      write `clone_box` by hand.
//   2. Implement `Clone` for `Box<dyn Shape>` using `clone_box`.
//   3. `duplicate` returns a copy of the drawing with every shape moved by (dx, dy). The original
//      must be unchanged.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   [Point { x: 1, y: 1 }, Polyline { points: [Point { x: 0, y: 0 }, Point { x: 5, y: 2 }] }]
//   [Point { x: 11, y: 1 }, Polyline { points: [Point { x: 10, y: 0 }, Point { x: 15, y: 2 }] }]
//
// `rbe` also runs the tests at the bottom of this file.

use std::fmt::Debug;

// The dyn-compatible half: returns a box, not `Self`.
trait ShapeClone {
    fn clone_box(&self) -> Box<dyn Shape>;
}

trait Shape: ShapeClone + Debug {
    fn translate(&mut self, dx: i32, dy: i32);
    fn anchor(&self) -> (i32, i32);
}

#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Debug, Clone, PartialEq)]
struct Polyline {
    points: Vec<Point>,
}

impl Shape for Point {
    fn translate(&mut self, dx: i32, dy: i32) {
        self.x += dx;
        self.y += dy;
    }
    fn anchor(&self) -> (i32, i32) {
        (self.x, self.y)
    }
}

impl Shape for Polyline {
    fn translate(&mut self, dx: i32, dy: i32) {
        for p in &mut self.points {
            p.translate(dx, dy);
        }
    }
    fn anchor(&self) -> (i32, i32) {
        self.points.first().map_or((0, 0), Point::anchor)
    }
}

fn duplicate(drawing: &[Box<dyn Shape>], dx: i32, dy: i32) -> Vec<Box<dyn Shape>> {
    todo!()
}

fn drawing() -> Vec<Box<dyn Shape>> {
    vec![
        Box::new(Point { x: 1, y: 1 }),
        Box::new(Polyline {
            points: vec![Point { x: 0, y: 0 }, Point { x: 5, y: 2 }],
        }),
    ]
}

fn main() {
    let original = drawing();
    let copy = duplicate(&original, 10, 0);
    println!("{original:?}\n{copy:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies_are_independent() {
        let original = drawing();
        let moved = duplicate(&original, 10, -1);
        let anchors = |d: &[Box<dyn Shape>]| d.iter().map(|s| s.anchor()).collect::<Vec<_>>();
        assert_eq!(anchors(&original), [(1, 1), (0, 0)]);
        assert_eq!(anchors(&moved), [(11, 0), (10, -1)]);
        assert_eq!(
            format!("{:?}", moved[1]),
            "Polyline { points: [Point { x: 10, y: -1 }, Point { x: 15, y: 1 }] }"
        );
    }

    #[test]
    fn box_clone() {
        let a: Box<dyn Shape> = Box::new(Point { x: 3, y: 4 });
        let mut b = a.clone();
        b.translate(1, 1);
        assert_eq!(a.anchor(), (3, 4));
        assert_eq!(b.anchor(), (4, 5));
    }
}
