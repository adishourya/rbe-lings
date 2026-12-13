use std::fmt::Debug;

// The dyn-compatible half: returns a box, not `Self`.
trait ShapeClone {
    fn clone_box(&self) -> Box<dyn Shape>;
}

// Written once for every cloneable shape. `'static` because a `Box<dyn Shape>` means
// `Box<dyn Shape + 'static>`: the clone can't borrow anything shorter-lived.
impl<T: Shape + Clone + 'static> ShapeClone for T {
    fn clone_box(&self) -> Box<dyn Shape> {
        Box::new(self.clone())
    }
}

// The box can't call `Clone` on its contents (that's not in the vtable), but it can call
// `clone_box`, which is.
impl Clone for Box<dyn Shape> {
    fn clone(&self) -> Self {
        self.clone_box()
    }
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
    let mut copy = drawing.to_vec();
    for shape in &mut copy {
        shape.translate(dx, dy);
    }
    copy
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
