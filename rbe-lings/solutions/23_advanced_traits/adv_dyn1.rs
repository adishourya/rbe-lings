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
        assert_eq!(words::<&u64>(), 1);
        assert_eq!(words::<&[u64]>(), 2); // pointer + length
        assert_eq!(words::<&str>(), 2); // a `str` is a `[u8]` underneath
        assert_eq!(words::<&dyn Shape>(), 2); // pointer + vtable
        assert_eq!(words::<Box<dyn Shape>>(), 2); // a Box is a pointer like any other
        assert_eq!(words::<Rc<str>>(), 2); // the length travels with the pointer, not the allocation
        assert_eq!(words::<Box<[u8; 64]>>(), 1); // sized: the length is in the type
    }

    #[test]
    fn wrappers() {
        assert_eq!(words::<Option<Box<dyn Shape>>>(), 2); // a null data pointer means None
        assert_eq!(words::<&&dyn Shape>(), 1); // points at a fat pointer, which is Sized
        assert_eq!(words::<[&dyn Shape; 3]>(), 6);
        assert_eq!(words::<Vec<Box<dyn Shape>>>(), 3); // ptr, capacity, len: the elements are on the heap
    }

    #[test]
    fn behind_the_pointer() {
        assert_eq!(layout(&Dot), (0, 1)); // zero-sized, but alignment is at least 1
        assert_eq!(layout(&Rect { w: 1.0, h: 1.0 }), (8, 4)); // two f32s
        let boxed: Box<dyn Debug> = Box::new([0u16; 5]);
        assert_eq!(size_of_val(&*boxed), 10); // the array, not the box
    }
}
