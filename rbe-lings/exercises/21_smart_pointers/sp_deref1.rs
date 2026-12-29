// GOAL
//   Practise implementing `Deref` so a wrapper behaves like a reference to its target, and deref
//   coercion (`&SortedVec<T>` -> `&[T]`) at call sites that expect a slice.
//
//   `SortedVec<T>` keeps its elements sorted. Reading it like a slice is fine; handing out a
//   `&mut [T]` would let callers break the order, so it gets `Deref` but deliberately NO
//   `DerefMut`.
//
// DO
//   1. Implement `Deref` for `SortedVec<T>` with `Target = [T]`.
//   2. Fill in `insert` so the vector stays sorted (duplicates allowed).
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   [1, 2, 3, 4, 5] len=5 first=Some(1) v[1]=2
//   median: Some(3)
//
// `rbe` also runs the tests at the bottom of this file.

use std::ops::Deref;

#[derive(Debug, Default)]
struct SortedVec<T> {
    items: Vec<T>,
}

impl<T: Ord> SortedVec<T> {
    fn new() -> Self {
        SortedVec { items: Vec::new() }
    }

    fn insert(&mut self, value: T) {
        todo!()
    }
}

impl<T> Deref for SortedVec<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        todo!()
    }
}

// Takes a plain slice: a `&SortedVec<T>` gets here by deref coercion.
fn median(values: &[i32]) -> Option<i32> {
    values.get(values.len() / 2).copied()
}

fn main() {
    let mut v = SortedVec::new();
    for x in [5, 1, 4, 2, 3] {
        v.insert(x);
    }
    // `len`, `first` and indexing are slice methods, reached through `Deref`.
    println!(
        "{:?} len={} first={:?} v[1]={}",
        &*v,
        v.len(),
        v.first(),
        v[1]
    );
    println!("median: {:?}", median(&v));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stays_sorted() {
        let mut v = SortedVec::new();
        for x in [3, 9, 1, 3, 7] {
            v.insert(x);
        }
        assert_eq!(&*v, &[1, 3, 3, 7, 9]);
        assert_eq!(v.len(), 5);
        assert_eq!(v[4], 9);
        assert!(v.contains(&7));
        assert_eq!(v.iter().sum::<i32>(), 23);
    }

    #[test]
    fn coerces_to_slice() {
        let mut v = SortedVec::new();
        assert_eq!(median(&v), None);
        v.insert(10);
        v.insert(-4);
        v.insert(2);
        assert_eq!(median(&v), Some(2));
    }

    #[test]
    fn strings() {
        let mut v = SortedVec::new();
        for w in ["pear", "apple", "fig"] {
            v.insert(w.to_string());
        }
        assert_eq!(v.join(","), "apple,fig,pear");
    }
}
