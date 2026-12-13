// Practises: `Box<T>` moves a value to the heap; the box itself is a pointer-sized value on the
// stack. `*` moves the value back out. `mem::size_of`/`size_of_val` measure stack size.
// RBE: Std library types → Box, stack and heap
//
// Fill in the `todo!()`s. In the `sizes` test, replace the 0s with the sizes (in bytes) you
// expect before you run it. This is x86_64: an `f64` is 8 bytes and a pointer is 8 bytes.

use std::mem;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

#[allow(dead_code)]
struct Rectangle {
    top_left: Point,
    bottom_right: Point,
}

fn origin() -> Point {
    Point { x: 0.0, y: 0.0 }
}

// TODO: return the origin, allocated on the heap.
fn boxed_origin() -> Box<Point> {
    todo!()
}

// TODO: if there is a box, move the point out of it (dereference it); otherwise the origin.
fn unbox_or_origin(b: Option<Box<Point>>) -> Point {
    todo!()
}

fn main() {
    let p = boxed_origin();
    println!(
        "{:?} lives on the heap; the box on the stack is {} bytes",
        p,
        mem::size_of_val(&p)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes() {
        // TODO: replace the 0s.
        assert_eq!(mem::size_of::<Point>(), 0);
        assert_eq!(mem::size_of::<Rectangle>(), 0);
        assert_eq!(mem::size_of::<Box<Rectangle>>(), 0);
    }

    #[test]
    fn boxing() {
        let b = boxed_origin();
        assert_eq!(*b, origin());
        // The value behind the box is still a whole `Point`.
        assert_eq!(mem::size_of_val(&*b), mem::size_of::<Point>());
    }

    #[test]
    fn unboxing() {
        let b = Box::new(Point { x: 1.0, y: 2.0 });
        assert_eq!(unbox_or_origin(Some(b)), Point { x: 1.0, y: 2.0 });
        assert_eq!(unbox_or_origin(None), origin());
    }
}
