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

fn main() {
    let mut v = MyVec::new();
    for x in [5, 3, 8] {
        v.push(x);
    }
    v.insert(1, 100);
    v.sort(); // a slice method, through `DerefMut`
    let removed = v.remove(0);
    println!(
        "{:?} removed {removed}, len {}, max {:?}",
        &*v,
        v.len(),
        v.iter().max()
    );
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
    fn slice_methods() {
        let mut v = MyVec::new();
        assert_eq!(&*v, &[] as &[i32]);
        for x in [3, 1, 2] {
            v.push(x);
        }
        assert_eq!(v.len(), 3);
        assert_eq!(v[0], 3);
        v[0] = 30;
        v.sort();
        assert_eq!(&*v, &[1, 2, 30]);
        assert_eq!(v.iter().sum::<i32>(), 33);
        assert!(v.contains(&2));
        assert_eq!(v.first(), Some(&1));
    }

    #[test]
    fn inserts() {
        let mut v = MyVec::new();
        v.insert(0, "b".to_string());
        v.insert(0, "a".to_string());
        v.insert(2, "d".to_string());
        v.insert(2, "c".to_string());
        for i in 0..10 {
            v.insert(4, i.to_string()); // forces growth while shifting nothing
        }
        assert_eq!(&v[..4], ["a", "b", "c", "d"]);
        assert_eq!(v.len(), 14);
        assert_eq!(v[4], "9");
        assert_eq!(v[13], "0");
    }

    #[test]
    fn removes() {
        let mut v = MyVec::new();
        for i in 0..6 {
            v.push(i * 10);
        }
        assert_eq!(v.remove(0), 0);
        assert_eq!(v.remove(4), 50);
        assert_eq!(v.remove(1), 20);
        assert_eq!(&*v, &[10, 30, 40]);
    }

    #[test]
    fn insert_remove_keep_ownership_straight() {
        DROPS.with(|d| d.set(0));
        {
            let mut v = MyVec::new();
            for i in 0..5 {
                v.insert(i / 2, noisy(i));
            }
            let r = v.remove(2);
            assert_eq!(drops(), 0);
            drop(r);
            assert_eq!(drops(), 1);
            let names: Vec<&str> = v.iter().map(|n| n.0.as_str()).collect();
            assert_eq!(names, ["1", "3", "2", "0"]);
        }
        assert_eq!(drops(), 5);
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn insert_past_the_end_panics() {
        let mut v = MyVec::new();
        v.push(1);
        v.insert(2, 5);
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn remove_past_the_end_panics() {
        let mut v = MyVec::new();
        v.push(1);
        v.remove(1);
    }
}
