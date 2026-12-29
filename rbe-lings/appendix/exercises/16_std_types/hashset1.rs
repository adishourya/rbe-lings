// Practises: `HashSet`: `insert` returns false for a value already present; set operations
// `union`, `intersection`, `difference`, `symmetric_difference`.
// RBE: Std library types → HashMap → HashSet
//
// Fill in the `todo!()`s. Sets have no order, so sort the results before returning them.

use std::collections::HashSet;

// TODO: true if any value appears twice. Use what `insert` returns; stop at the first repeat.
fn has_duplicates(xs: &[i32]) -> bool {
    todo!()
}

fn to_sorted(set: HashSet<i32>) -> Vec<i32> {
    let mut v: Vec<i32> = set.into_iter().collect();
    v.sort();
    v
}

// Values in `a` or `b` (or both).
fn union(a: &HashSet<i32>, b: &HashSet<i32>) -> Vec<i32> {
    todo!()
}

// Values in both.
fn common(a: &HashSet<i32>, b: &HashSet<i32>) -> Vec<i32> {
    todo!()
}

// Values in `a` but not in `b`.
fn only_in_first(a: &HashSet<i32>, b: &HashSet<i32>) -> Vec<i32> {
    todo!()
}

// Values in exactly one of them.
fn in_exactly_one(a: &HashSet<i32>, b: &HashSet<i32>) -> Vec<i32> {
    todo!()
}

fn main() {
    let a: HashSet<i32> = [1, 2, 3].into();
    let b: HashSet<i32> = [2, 3, 4].into();
    println!("union {:?}, common {:?}", union(&a, &b), common(&a, &b));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicates() {
        assert!(has_duplicates(&[1, 2, 3, 2]));
        assert!(!has_duplicates(&[1, 2, 3]));
        assert!(!has_duplicates(&[]));
    }

    #[test]
    fn set_operations() {
        let a: HashSet<i32> = [1, 2, 3].into();
        let b: HashSet<i32> = [2, 3, 4].into();
        assert_eq!(union(&a, &b), [1, 2, 3, 4]);
        assert_eq!(common(&a, &b), [2, 3]);
        assert_eq!(only_in_first(&a, &b), [1]);
        assert_eq!(only_in_first(&b, &a), [4]);
        assert_eq!(in_exactly_one(&a, &b), [1, 4]);
    }
}
