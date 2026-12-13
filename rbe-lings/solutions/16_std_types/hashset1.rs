use std::collections::HashSet;

fn has_duplicates(xs: &[i32]) -> bool {
    let mut seen = HashSet::new();
    // `insert` returns false when the value was already in the set.
    xs.iter().any(|x| !seen.insert(x))
}

fn to_sorted(set: HashSet<i32>) -> Vec<i32> {
    let mut v: Vec<i32> = set.into_iter().collect();
    v.sort();
    v
}

// The set operations return lazy iterators of `&i32`; `copied` + `collect` builds a new set.
fn union(a: &HashSet<i32>, b: &HashSet<i32>) -> Vec<i32> {
    to_sorted(a.union(b).copied().collect())
}

fn common(a: &HashSet<i32>, b: &HashSet<i32>) -> Vec<i32> {
    to_sorted(a.intersection(b).copied().collect())
}

fn only_in_first(a: &HashSet<i32>, b: &HashSet<i32>) -> Vec<i32> {
    to_sorted(a.difference(b).copied().collect())
}

fn in_exactly_one(a: &HashSet<i32>, b: &HashSet<i32>) -> Vec<i32> {
    to_sorted(a.symmetric_difference(b).copied().collect())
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
