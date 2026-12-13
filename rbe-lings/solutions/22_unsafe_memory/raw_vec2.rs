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

    // Drops the elements from `new_len` on; does nothing if `new_len >= len`.
    fn truncate(&mut self, new_len: usize) {
        if new_len >= self.len {
            return;
        }
        let tail = ptr::slice_from_raw_parts_mut(
            // SAFETY: `new_len < len <= cap`: in bounds.
            unsafe { self.ptr.as_ptr().add(new_len) },
            self.len - new_len,
        );
        // Set `len` BEFORE dropping: if an element's `Drop` panics, `drop_in_place` still drops
        // the rest of the tail, and our own `Drop` must not see (and drop again) any of them.
        self.len = new_len;
        // SAFETY: the tail holds initialised elements that no longer belong to the vector.
        unsafe { ptr::drop_in_place(tail) };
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
    for i in 0..6 {
        v.push(vec![i; 3]);
    }
    v.truncate(2);
    println!("len={} last={:?}", v.len(), v.pop());
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    thread_local! {
        static DROPS: Cell<usize> = const { Cell::new(0) };
    }

    fn drops() -> usize {
        DROPS.with(|d| d.get())
    }

    // Counts its drops; the `String` makes double drops or leaks visible to tools, too.
    #[derive(Debug, PartialEq)]
    struct Noisy(String);

    fn noisy(i: usize) -> Noisy {
        Noisy(i.to_string())
    }

    impl Drop for Noisy {
        fn drop(&mut self) {
            DROPS.with(|d| d.set(d.get() + 1));
        }
    }

    #[test]
    fn drop_drops_every_element_once() {
        DROPS.with(|d| d.set(0));
        {
            let mut v = MyVec::new();
            for i in 0..10 {
                v.push(noisy(i));
            }
            drop(v.pop());
            assert_eq!(drops(), 1);
        }
        assert_eq!(drops(), 10);
    }

    #[test]
    fn empty_vectors_are_fine() {
        let v: MyVec<String> = MyVec::new();
        drop(v);
        let mut v = MyVec::new();
        v.push(String::from("x"));
        v.pop();
        drop(v);
    }

    #[test]
    fn truncate_drops_the_tail() {
        DROPS.with(|d| d.set(0));
        let mut v = MyVec::new();
        for i in 0..8 {
            v.push(noisy(i));
        }
        v.truncate(10);
        assert_eq!((v.len(), drops()), (8, 0));
        v.truncate(5);
        assert_eq!((v.len(), drops()), (5, 3));
        assert_eq!(v.pop(), Some(noisy(4)));
        assert_eq!(drops(), 5); // the popped one + the temporary `noisy(4)`
        v.truncate(0);
        assert_eq!((v.len(), drops()), (0, 9));
        v.push(noisy(1));
        drop(v);
        assert_eq!(drops(), 10);
    }

    #[test]
    fn nothing_leaks() {
        let token = std::rc::Rc::new(());
        {
            let mut v = MyVec::new();
            for _ in 0..100 {
                v.push(std::rc::Rc::clone(&token));
            }
            v.truncate(30);
            assert_eq!(std::rc::Rc::strong_count(&token), 31);
        }
        assert_eq!(std::rc::Rc::strong_count(&token), 1);
    }
}
