// GOAL
//   Practise zero-sized types in a raw container: no allocation at all, a capacity of
//   `usize::MAX`, pointer arithmetic that never moves, and never calling `alloc`/`dealloc` with a
//   zero-size layout (UB).
//
//   The complete `MyVec` so far. It refuses ZSTs: `MyVec::<()>::new()` panics.
//
// DO
//   1. In `new`, accept ZSTs: they need no buffer, so give them a capacity of `usize::MAX` (then
//      `push` never calls `grow`). Make `grow` panic with "capacity overflow" if it's ever reached
//      for a ZST.
//   2. In `Drop for MyVec`, don't `dealloc` for a ZST: no buffer was ever allocated.
//   3. Do the same in `Drop for IntoIter`.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   len=1000 cap=18446744073709551615
//   1000
//
// `rbe` also runs the tests at the bottom of this file.

use std::alloc::{self, Layout};
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut};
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
        // TODO (1): support zero-sized types instead of refusing them.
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

    // Inserts at `index`, shifting everything after it one slot right. Panics if `index > len`.
    fn insert(&mut self, index: usize, value: T) {
        assert!(index <= self.len, "insert index out of bounds");
        if self.len == self.cap {
            self.grow();
        }
        // SAFETY: `len < cap`, so slots `index..=len` are in bounds. `ptr::copy` is memmove:
        // the source `index..len` and destination `index+1..len+1` overlap. After it, slot
        // `index` holds a stale bitwise copy, which `write` overwrites without dropping.
        unsafe {
            let p = self.ptr.as_ptr().add(index);
            ptr::copy(p, p.add(1), self.len - index);
            p.write(value);
        }
        self.len += 1;
    }

    // Removes and returns the element at `index`, shifting the rest left. Panics if out of bounds.
    fn remove(&mut self, index: usize) -> T {
        assert!(index < self.len, "remove index out of bounds");
        // SAFETY: `index < len`: slot `index` is initialised. `read` moves it out, then the
        // copy overwrites that slot with the tail, so every element is owned exactly once.
        unsafe {
            let p = self.ptr.as_ptr().add(index);
            let value = p.read();
            ptr::copy(p.add(1), p, self.len - index - 1);
            self.len -= 1;
            value
        }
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
        // TODO (2): what if `T` is zero-sized?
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

impl<T> Deref for MyVec<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        // SAFETY: the first `len` slots are initialised; `ptr` is non-null and aligned even
        // when `cap == 0` (dangling is fine for an empty slice). The slice borrows `self`, so the
        // buffer can't be reallocated or freed while it's alive.
        unsafe { std::slice::from_raw_parts(self.ptr.as_ptr(), self.len) }
    }
}

impl<T> DerefMut for MyVec<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        // SAFETY: as above, and `&mut self` makes the access unique.
        unsafe { std::slice::from_raw_parts_mut(self.ptr.as_ptr(), self.len) }
    }
}

// Owns the buffer of a consumed `MyVec`. Slots `start..end` are still initialised and owned by
// the iterator; everything else has been moved out already.
struct IntoIter<T> {
    buf: NonNull<T>,
    cap: usize,
    start: usize,
    end: usize,
    _owns: PhantomData<T>,
}

impl<T> IntoIterator for MyVec<T> {
    type Item = T;
    type IntoIter = IntoIter<T>;

    fn into_iter(self) -> IntoIter<T> {
        // Take the buffer over, and make sure `MyVec`'s `Drop` never runs: it would drop the
        // elements and free the buffer that the iterator now owns.
        let vec = std::mem::ManuallyDrop::new(self);
        IntoIter {
            buf: vec.ptr,
            cap: vec.cap,
            start: 0,
            end: vec.len,
            _owns: PhantomData,
        }
    }
}

impl<T> Iterator for IntoIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        if self.start == self.end {
            return None;
        }
        // SAFETY: `start < end`, so slot `start` is initialised and still ours. Bumping `start`
        // hands its ownership to the caller.
        let item = unsafe { self.buf.as_ptr().add(self.start).read() };
        self.start += 1;
        Some(item)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.end - self.start;
        (n, Some(n))
    }
}

impl<T> DoubleEndedIterator for IntoIter<T> {
    fn next_back(&mut self) -> Option<T> {
        if self.start == self.end {
            return None;
        }
        self.end -= 1;
        // SAFETY: slot `end` (the old last one) is initialised and still ours.
        Some(unsafe { self.buf.as_ptr().add(self.end).read() })
    }
}

impl<T> Drop for IntoIter<T> {
    fn drop(&mut self) {
        // Drop what the caller didn't take, then free the buffer.
        let rest = ptr::slice_from_raw_parts_mut(
            // SAFETY: `start <= end <= cap`: in bounds (or one past the end).
            unsafe { self.buf.as_ptr().add(self.start) },
            self.end - self.start,
        );
        // SAFETY: slots `start..end` are initialised and owned only by us.
        unsafe { ptr::drop_in_place(rest) };
        // TODO (3): and here?
        if self.cap != 0 {
            // SAFETY: the buffer was allocated by `MyVec` with `Layout::array::<T>(cap)`.
            unsafe {
                alloc::dealloc(
                    self.buf.as_ptr().cast::<u8>(),
                    Layout::array::<T>(self.cap).unwrap(),
                )
            };
        }
    }
}

fn main() {
    let mut units = MyVec::new();
    for _ in 0..1000 {
        units.push(());
    }
    println!("len={} cap={}", units.len(), units.capacity());
    println!("{}", units.into_iter().count());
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

    // A zero-sized type with a destructor: its drops must still be counted exactly.
    #[derive(Debug, PartialEq)]
    struct Token;

    impl Drop for Token {
        fn drop(&mut self) {
            DROPS.with(|d| d.set(d.get() + 1));
        }
    }

    #[test]
    fn units() {
        let mut v = MyVec::new();
        assert_eq!(v.capacity(), usize::MAX);
        for _ in 0..100_000 {
            v.push(());
        }
        assert_eq!(v.len(), 100_000);
        assert_eq!(v.pop(), Some(()));
        v.insert(5, ());
        v.remove(0);
        assert_eq!(v.len(), 99_999);
        assert_eq!(v.iter().count(), 99_999);
        assert_eq!(v.into_iter().count(), 99_999);
    }

    #[test]
    fn zst_drops_counted() {
        DROPS.with(|d| d.set(0));
        {
            let mut v = MyVec::new();
            for _ in 0..10 {
                v.push(Token);
            }
            drop(v.pop());
            drop(v.remove(3));
            assert_eq!(drops(), 2);
            assert_eq!(v.len(), 8);
        }
        assert_eq!(drops(), 10);
    }

    #[test]
    fn zst_into_iter_drops() {
        DROPS.with(|d| d.set(0));
        let mut v = MyVec::new();
        for _ in 0..6 {
            v.push(Token);
        }
        let mut it = v.into_iter();
        drop(it.next());
        drop(it.next_back());
        assert_eq!(drops(), 2);
        drop(it);
        assert_eq!(drops(), 6);
    }

    #[test]
    fn sized_types_still_work() {
        let mut v = MyVec::new();
        for i in 0..20 {
            v.push(i.to_string());
        }
        assert_eq!(v.capacity(), 32);
        v.insert(0, "first".into());
        assert_eq!(v.remove(0), "first");
        assert_eq!(v.into_iter().next_back().as_deref(), Some("19"));
    }
}
