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
        // `binary_search` returns `Err(i)` with the slot that keeps the order when the value is
        // missing, and `Ok(i)` on a match; inserting at either keeps the vector sorted.
        let at = self.items.binary_search(&value).unwrap_or_else(|i| i);
        self.items.insert(at, value);
    }
}

impl<T> Deref for SortedVec<T> {
    type Target = [T];

    // Deref to the slice, not to the `Vec`: a `&Vec` would expose nothing extra, and `[T]` is
    // the honest "read-only view of my elements". Without `DerefMut`, `v.sort_by(...)` or
    // `v[0] = x` don't compile, which is exactly the invariant we want.
    fn deref(&self) -> &[T] {
        &self.items
    }
}

fn median(values: &[i32]) -> Option<i32> {
    values.get(values.len() / 2).copied()
}

fn main() {
    let mut v = SortedVec::new();
    for x in [5, 1, 4, 2, 3] {
        v.insert(x);
    }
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
