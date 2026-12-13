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

fn boxed_origin() -> Box<Point> {
    Box::new(origin())
}

fn unbox_or_origin(b: Option<Box<Point>>) -> Point {
    match b {
        // `*b` moves the `Point` out of the box; the heap allocation is freed right here.
        Some(b) => *b,
        None => origin(),
    }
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
        // Two f64s; two Points; and a Box is just one pointer, however big its contents.
        assert_eq!(mem::size_of::<Point>(), 16);
        assert_eq!(mem::size_of::<Rectangle>(), 32);
        assert_eq!(mem::size_of::<Box<Rectangle>>(), 8);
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
