// GOAL
//   Practise the heart of a `Vec`: a `NonNull<T>` buffer from `std::alloc`, growing it with
//   `alloc`/`realloc` and `Layout::array`, and moving values in and out with `ptr::write`/`read`.
//
//   This is the first of five `MyVec` exercises; each one starts from the previous solution. The
//   struct, its invariant and `Drop` are given.
//
// DO
//   1. Fill in `grow`: new capacity 4 if empty, else double. First allocation with `alloc::alloc`,
//      later ones with `alloc::realloc`; handle a null result.
//   2. Fill in `push` and `pop`.
//
// RULES
//   - Leave `main` and the tests as they are.
//   - Write a `// SAFETY:` comment at each `unsafe` block of yours that says why it's right.
//     (`rbe` doesn't check this one.)
//
// PRINTS, when it's right
//   len=5 cap=8 pop=Some("e")
//
// `rbe` also runs the tests at the bottom of this file.

use std::alloc::{self, Layout};
use std::marker::PhantomData;
use std::ptr::{self, NonNull};

// Invariant:
// - `ptr` is `NonNull::dangling()` if `cap == 0`; otherwise it was allocated with
//   `Layout::array::<T>(cap)`.
// - `len <= cap`, and the first `len` slots hold initialised `T`s; the rest are uninitialised.
struct MyVec<T> {
    ptr: NonNull<T>,
    cap: usize,
    len: usize,
    _owns: PhantomData<T>,
}

// SAFETY: `MyVec<T>` owns its `T`s exclusively (no shared pointers into the buffer escape), so
// it can cross threads exactly when `T` can, like `Vec<T>`.
unsafe impl<T: Send> Send for MyVec<T> {}
// SAFETY: `&MyVec<T>` only gives out `&T`s.
unsafe impl<T: Sync> Sync for MyVec<T> {}

// Not every program uses the whole API; that's fine for a container.
#[allow(dead_code)]
impl<T> MyVec<T> {
    fn new() -> Self {
        assert!(
            size_of::<T>() != 0,
            "MyVec doesn't support zero-sized types yet"
        );
        MyVec {
            ptr: NonNull::dangling(),
            cap: 0,
            len: 0,
            _owns: PhantomData,
        }
    }

    // Doubles the capacity (or starts at 4).
    fn grow(&mut self) {
        todo!()
    }

    fn push(&mut self, value: T) {
        todo!()
    }

    fn pop(&mut self) -> Option<T> {
        todo!()
    }

    fn len(&self) -> usize {
        self.len
    }

    fn is_empty(&self) -> bool {
        self.len == 0
    }

    fn capacity(&self) -> usize {
        self.cap
    }
}

impl<T> Drop for MyVec<T> {
    fn drop(&mut self) {
        // Drop the elements first (all at once, as a slice), then free the memory.
        let elems = ptr::slice_from_raw_parts_mut(self.ptr.as_ptr(), self.len);
        // SAFETY: the first `len` slots are initialised, and nothing uses them afterwards.
        unsafe { ptr::drop_in_place(elems) };
        if self.cap != 0 {
            // SAFETY: `cap != 0`, so `ptr` was allocated with exactly this layout.
            unsafe {
                alloc::dealloc(
                    self.ptr.as_ptr().cast::<u8>(),
                    Layout::array::<T>(self.cap).unwrap(),
                )
            };
        }
    }
}

fn main() {
    let mut v = MyVec::new();
    for w in ["a", "b", "c", "d", "e"] {
        v.push(w.to_string());
    }
    println!("len={} cap={} pop={:?}", v.len(), v.capacity(), v.pop());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_pop() {
        let mut v = MyVec::new();
        assert_eq!(v.pop(), None);
        v.push(1);
        v.push(2);
        v.push(3);
        assert_eq!(v.len(), 3);
        assert_eq!(v.pop(), Some(3));
        v.push(4);
        assert_eq!(v.pop(), Some(4));
        assert_eq!(v.pop(), Some(2));
        assert_eq!(v.pop(), Some(1));
        assert_eq!(v.pop(), None);
        assert!(v.is_empty());
    }

    #[test]
    fn growth() {
        let mut v = MyVec::new();
        let mut caps = vec![v.capacity()];
        for i in 0..17u64 {
            v.push(i);
            if *caps.last().unwrap() != v.capacity() {
                caps.push(v.capacity());
            }
        }
        assert_eq!(caps, [0, 4, 8, 16, 32]);
    }

    #[test]
    fn many_strings_survive_reallocation() {
        let mut v = MyVec::new();
        for i in 0..10_000 {
            v.push(i.to_string());
        }
        assert_eq!(v.len(), 10_000);
        for i in (0..10_000).rev() {
            assert_eq!(v.pop(), Some(i.to_string()));
        }
    }

    #[test]
    fn alignment_respected() {
        #[derive(Debug, PartialEq)]
        #[repr(align(64))]
        struct Big(u8);
        let mut v = MyVec::new();
        for i in 0..10 {
            v.push(Big(i));
        }
        assert_eq!(v.ptr.as_ptr() as usize % 64, 0);
        assert_eq!(v.pop(), Some(Big(9)));
    }
}
