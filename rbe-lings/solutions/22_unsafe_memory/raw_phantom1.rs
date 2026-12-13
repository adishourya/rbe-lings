use std::marker::PhantomData;

struct User {
    name: String,
}

struct Order;

struct Id<T> {
    raw: u32,
    // `fn() -> T` mentions `T` without owning one: no drop-check obligations, and `Id<T>` is
    // `Send + Sync` whatever `T` is. `PhantomData<T>` would claim "I own a `T`".
    _marker: PhantomData<fn() -> T>,
}

impl<T> Id<T> {
    fn new(raw: u32) -> Self {
        Id {
            raw,
            _marker: PhantomData,
        }
    }
}

// Derives would add `T: Clone` / `T: PartialEq` bounds, because they can't know `T` is only
// phantom. Copying an id never copies a `T`, so these impls need no bounds.
impl<T> Clone for Id<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Id<T> {}

impl<T> PartialEq for Id<T> {
    fn eq(&self, other: &Self) -> bool {
        self.raw == other.raw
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
    // "Acts like a `&'a T`": the borrow checker now keeps the slice borrowed for as long as
    // the iterator (and its items) live, exactly like `slice::Iter<'a, T>`.
    _slice: PhantomData<&'a T>,
}

impl<'a, T> Every<'a, T> {
    fn new(s: &'a [T], step: usize) -> Self {
        assert!(step > 0);
        Every {
            ptr: s.as_ptr(),
            remaining: s.len(),
            step,
            _slice: PhantomData,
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
