// GOAL
//   Practise variance. A container that stores `*mut T` is invariant in `T`; storing `NonNull<T>`
//   (covariant) plus `PhantomData<T>` (ownership, for drop check) makes it behave like `Box<T>`.
//
//   `MyBox<T>` is a hand-made `Box<T>`.
//
// DO
//   1. The test `covariant` doesn't compile: "lifetime may not live long enough". A
//      `MyBox<&'static str>` can't be used as a `MyBox<&'a str>` because `*mut T` makes `MyBox`
//      invariant. Change the `ptr` field to `NonNull<T>` and add a `PhantomData<T>` field saying
//      that `MyBox` owns a `T`. Update the methods.
//   2. Fill in `into_inner`: move the value out and free the allocation WITHOUT dropping the value
//      (and without running `MyBox`'s own `Drop`).
//
// RULES
//   - Leave `main` and the tests as they are.
//   - Write a `// SAFETY:` comment at each `unsafe` block of yours that says why it's right.
//     (`rbe` doesn't check this one.)
//
// PRINTS, when it's right
//   static
//
// `rbe` also runs the tests at the bottom of this file.

use std::marker::PhantomData;
use std::ptr::NonNull;

struct MyBox<T> {
    ptr: *mut T,
}

impl<T> MyBox<T> {
    fn new(value: T) -> Self {
        MyBox {
            ptr: Box::into_raw(Box::new(value)),
        }
    }

    fn get(&self) -> &T {
        // SAFETY: `ptr` came from `Box::into_raw` and is owned by `self` until drop.
        unsafe { &*self.ptr }
    }

    fn into_inner(self) -> T {
        todo!()
    }
}

impl<T> Drop for MyBox<T> {
    fn drop(&mut self) {
        // SAFETY: `ptr` came from `Box::into_raw` and is freed only here.
        drop(unsafe { Box::from_raw(self.ptr) });
    }
}

// Both boxes must have the same type, so a `MyBox<&'static str>` must shrink to the shorter
// lifetime: that's covariance.
fn pick<'a>(a: MyBox<&'a str>, b: MyBox<&'a str>, first: bool) -> &'a str {
    if first { a.get() } else { b.get() }
}

fn main() {
    let local = String::from("local");
    let s = MyBox::new("static");
    println!("{}", pick(s, MyBox::new(&local), true));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;

    #[test]
    fn covariant() {
        let local = String::from("short-lived");
        let forever: MyBox<&'static str> = MyBox::new("forever");
        let short = MyBox::new(local.as_str());
        assert_eq!(pick(forever, short, false), "short-lived");
    }

    #[test]
    fn drops_once() {
        let token = Rc::new(());
        let b = MyBox::new(Rc::clone(&token));
        assert_eq!(Rc::strong_count(b.get()), 2);
        drop(b);
        assert_eq!(Rc::strong_count(&token), 1);
    }

    #[test]
    fn into_inner_moves_out() {
        let token = Rc::new(());
        let b = MyBox::new(Rc::clone(&token));
        let inner = b.into_inner();
        // Not dropped by `into_inner`, and not dropped twice later.
        assert_eq!(Rc::strong_count(&token), 2);
        drop(inner);
        assert_eq!(Rc::strong_count(&token), 1);
        assert_eq!(MyBox::new(String::from("x")).into_inner(), "x");
    }
}
