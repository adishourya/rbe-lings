// Practises: classic, tuple and unit structs; nested structs; struct update syntax; destructuring.
// RBE: Custom Types → Structures

#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: f32,
    y: f32,
}

#[derive(Debug, PartialEq)]
struct Rectangle {
    top_left: Point,
    bottom_right: Point,
}

// TODO: implement `rect_area` and `square`.
fn rect_area(rect: &Rectangle) -> f32 {
    // Destructure the rectangle in a `let`:
    //   let Rectangle { top_left: Point { x: x1, y: y1 }, bottom_right: Point { x: x2, y: y2 } } = rect;
    // y grows upwards, so the top-left corner has the larger y.
    todo!()
}

fn square(p: Point, side: f32) -> Rectangle {
    // A square whose top-left corner is `p`.
    // Bonus: build the bottom-right point with struct update syntax: `Point { x: ..., ..p }`.
    todo!()
}

// A unit struct has no fields at all.
struct Unit;

fn main() {
    let _unit = Unit;
    let r = square(Point { x: 0.0, y: 0.0 }, 2.0);
    println!("{r:?} has area {}", rect_area(&r));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn area() {
        let r = Rectangle {
            top_left: Point { x: 1.0, y: 4.0 },
            bottom_right: Point { x: 3.0, y: 1.0 },
        };
        assert_eq!(rect_area(&r), 6.0);
    }

    #[test]
    fn squares() {
        let r = square(Point { x: 1.0, y: 5.0 }, 2.0);
        assert_eq!(
            r,
            Rectangle {
                top_left: Point { x: 1.0, y: 5.0 },
                bottom_right: Point { x: 3.0, y: 3.0 },
            }
        );
        assert_eq!(rect_area(&r), 4.0);
    }
}
