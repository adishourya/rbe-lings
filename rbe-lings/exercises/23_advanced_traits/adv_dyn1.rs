// GOAL
//   Practise thin vs fat pointers (data pointer + length, or data pointer + vtable), and the size
//   and alignment that a vtable records for the concrete type behind a `dyn`.
//
// DO
//   1. Predict every number, then replace the 0s in the tests. `words::<T>()` is the size of `T`
//      in machine words (so the answers are the same on 32- and 64-bit targets). Work them out
//      before running anything: the point is to know *why* each one is what it is.
//
// RULES
//   - Leave `main` as it is. In the tests, change only what the steps say.
//
// PRINTS
//   Two lines about the layout of shapes, and one about the size of `&dyn Shape`. They aren't
//   shown here, because they're among the answers.
//
// `rbe` also runs the tests at the bottom of this file.

use std::fmt::Debug;
use std::mem::{align_of_val, size_of, size_of_val};
use std::rc::Rc;

fn words<T>() -> usize {
    size_of::<T>() / size_of::<usize>()
}

trait Shape: Debug {
    fn area(&self) -> f64;
}

#[derive(Debug)]
struct Dot;

#[derive(Debug)]
struct Rect {
    w: f32,
    h: f32,
}

impl Shape for Dot {
    fn area(&self) -> f64 {
        0.0
    }
}

impl Shape for Rect {
    fn area(&self) -> f64 {
        f64::from(self.w * self.h)
    }
}

// (size_of_val, align_of_val) of whatever is behind the trait object, read from its vtable.
fn layout(shape: &dyn Shape) -> (usize, usize) {
    (size_of_val(shape), align_of_val(shape))
}

fn main() {
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Dot), Box::new(Rect { w: 2.0, h: 3.0 })];
    for s in &shapes {
        println!("{s:?}: area {}, layout {:?}", s.area(), layout(&**s));
    }
    println!("&dyn Shape is {} words", words::<&dyn Shape>());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pointer_widths() {
        assert_eq!(words::<&u64>(), 0);
        assert_eq!(words::<&[u64]>(), 0);
        assert_eq!(words::<&str>(), 0);
        assert_eq!(words::<&dyn Shape>(), 0);
        assert_eq!(words::<Box<dyn Shape>>(), 0);
        assert_eq!(words::<Rc<str>>(), 0);
        assert_eq!(words::<Box<[u8; 64]>>(), 0);
    }

    #[test]
    fn wrappers() {
        assert_eq!(words::<Option<Box<dyn Shape>>>(), 0);
        assert_eq!(words::<&&dyn Shape>(), 0);
        assert_eq!(words::<[&dyn Shape; 3]>(), 0);
        assert_eq!(words::<Vec<Box<dyn Shape>>>(), 0);
    }

    #[test]
    fn behind_the_pointer() {
        assert_eq!(layout(&Dot), (0, 0));
        assert_eq!(layout(&Rect { w: 1.0, h: 1.0 }), (0, 0));
        let boxed: Box<dyn Debug> = Box::new([0u16; 5]);
        assert_eq!(size_of_val(&*boxed), 0);
    }
}
