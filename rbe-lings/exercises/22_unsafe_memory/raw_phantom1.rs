// GOAL
//   Practise `PhantomData` for type and lifetime parameters that no field uses (error E0392):
//   typed ids with `PhantomData<fn() -> T>`, and a raw-pointer iterator tied to its slice with
//   `PhantomData<&'a T>`.
//
// DO
//   1. `Id<T>` doesn't compile: "type parameter `T` is never used". Add a `PhantomData` field.
//      Pick the variant that doesn't claim to own a `T` (an id doesn't own a user).
//   2. `#[derive(Clone, Copy, PartialEq)]` would require `T: Clone` etc., and `User` is none of
//      those. Implement `Clone`, `Copy` and `PartialEq` for `Id<T>` by hand, with no bounds.
//   3. `Every<'a, T>` doesn't compile: "lifetime parameter `'a` is never used". Add the
//      `PhantomData` that says "this borrows a `[T]` for `'a`".
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   Ann Ann
//   [1, 3, 5]
//
// `rbe` also runs the tests at the bottom of this file.

use std::marker::PhantomData;

struct User {
    name: String,
}

struct Order;

struct Id<T> {
    raw: u32,
}

impl<T> Id<T> {
    fn new(raw: u32) -> Self {
        Id { raw }
    }
}

// A table of `T`s you can only index with an `Id<T>`: an `Id<Order>` won't compile here.
struct Table<T> {
    rows: Vec<T>,
}

impl<T> Table<T> {
    fn insert(&mut self, row: T) -> Id<T> {
        self.rows.push(row);
        Id::new(self.rows.len() as u32 - 1)
    }

    fn get(&self, id: Id<T>) -> &T {
        &self.rows[id.raw as usize]
    }
}

// Yields every `step`-th element of a slice, walking a raw pointer.
struct Every<'a, T> {
    ptr: *const T,
    remaining: usize, // elements left in the slice, counting the one at `ptr`
    step: usize,
}

impl<'a, T> Every<'a, T> {
    fn new(s: &'a [T], step: usize) -> Self {
        assert!(step > 0);
        Every {
            ptr: s.as_ptr(),
            remaining: s.len(),
            step,
        }
    }
}

impl<'a, T> Iterator for Every<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        if self.remaining == 0 {
            return None;
        }
        // SAFETY: `remaining > 0`, so `ptr` points at an element of the slice borrowed for 'a.
        let item = unsafe { &*self.ptr };
        let jump = self.step.min(self.remaining);
        // SAFETY: `jump <= remaining`, so we land in bounds or exactly one past the end.
        self.ptr = unsafe { self.ptr.add(jump) };
        self.remaining -= jump;
        Some(item)
    }
}

fn main() {
    let mut users = Table { rows: vec![] };
    let ann = users.insert(User { name: "Ann".into() });
    let copy = ann; // `Id` is `Copy`
    println!("{} {}", users.get(ann).name, users.get(copy).name);
    let v = [1, 2, 3, 4, 5];
    println!("{:?}", Every::new(&v, 2).collect::<Vec<_>>());
    let _ = Id::<Order>::new(0);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cloned<C: Clone>(c: &C) -> C {
        c.clone()
    }

    #[test]
    fn typed_ids() {
        let mut users = Table { rows: vec![] };
        let a = users.insert(User { name: "a".into() });
        let b = users.insert(User { name: "b".into() });
        let a2 = a; // copied, not moved
        assert!(a == a2 && a != b);
        assert_eq!(users.get(a).name, "a");
        assert_eq!(users.get(cloned(&b)).name, "b");
        // Zero cost: an id is just its `u32`.
        assert_eq!(size_of::<Id<User>>(), 4);
        assert_eq!(Id::<Order>::new(7).raw, 7);
    }

    #[test]
    fn every() {
        let v: Vec<i32> = (0..10).collect();
        assert_eq!(Every::new(&v, 3).copied().collect::<Vec<_>>(), [0, 3, 6, 9]);
        assert_eq!(Every::new(&v, 1).count(), 10);
        assert_eq!(Every::new(&v, 20).copied().collect::<Vec<_>>(), [0]);
        assert_eq!(Every::new(&[] as &[i32], 2).next(), None);
        // The items borrow from `v` (not from the iterator), like `slice::Iter`.
        let first = Every::new(&v, 2).next().unwrap();
        assert_eq!(*first, 0);
    }
}
