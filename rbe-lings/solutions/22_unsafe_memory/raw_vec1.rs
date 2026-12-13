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
        let new_cap = if self.cap == 0 { 4 } else { 2 * self.cap };
        // `Layout::array` fails if `new_cap * size_of::<T>()` overflows or exceeds `isize::MAX`.
        let new_layout = Layout::array::<T>(new_cap).expect("capacity overflow");
        let new_ptr = if self.cap == 0 {
            // SAFETY: `new_cap >= 4` and `T` isn't zero-sized, so the layout is non-zero.
            unsafe { alloc::alloc(new_layout) }
        } else {
            let old_layout = Layout::array::<T>(self.cap).unwrap();
            // SAFETY: by the invariant `ptr` was allocated with `old_layout`; the new size is
            // non-zero and was checked by `Layout::array`. `realloc` moves the initialised
            // elements along with the block (a bitwise move: fine for any `T`).
            unsafe {
                alloc::realloc(
                    self.ptr.as_ptr().cast::<u8>(),
                    old_layout,
                    new_layout.size(),
                )
            }
        };
        // On failure, the old block (if any) is still valid, but we abort like `Vec` does.
        self.ptr = match NonNull::new(new_ptr.cast::<T>()) {
            Some(p) => p,
            None => alloc::handle_alloc_error(new_layout),
        };
        self.cap = new_cap;
    }

    fn push(&mut self, value: T) {
        if self.len == self.cap {
            self.grow();
        }
        // SAFETY: `len < cap` now, so slot `len` is inside the allocation. It's uninitialised,
        // so `write` (which doesn't drop the old contents) is the right way to fill it.
        unsafe { self.ptr.as_ptr().add(self.len).write(value) };
        self.len += 1;
    }

    fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        // Shrink `len` first: from now on slot `len` counts as uninitialised, so the value we
        // read out has exactly one owner (the caller).
        self.len -= 1;
        // SAFETY: slot `len` (the old last element) is initialised and in bounds.
        Some(unsafe { self.ptr.as_ptr().add(self.len).read() })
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
