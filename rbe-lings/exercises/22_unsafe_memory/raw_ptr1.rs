// GOAL
//   Practise raw pointer arithmetic (`add`, `sub`, `offset_from`), reading through `*const T`, and
//   `ptr::swap`, keeping every pointer inside its allocation.
//
//   Implement these with raw pointers (no indexing, no slice methods in the loops), each `unsafe`
//   block with a `// SAFETY:` comment saying why the pointers are in bounds.
//
// DO
//   1. `sum_strided`: add up elements 0, step, 2*step, ... of `values`.
//   2. `reverse`: swap the first and last elements, then move both pointers inwards.
//   3. `index_of`: the position of the first element equal to `needle`, found by walking a pointer
//      forward and using `offset_from` to turn it back into an index.
//
// RULES
//   - Leave `main` and the tests as they are.
//   - Write a `// SAFETY:` comment at each `unsafe` block of yours that says why it's right.
//     (`rbe` doesn't check this one.)
//
// PRINTS, when it's right
//   ["three", "two", "one"] Some(1)
//   9
//
// `rbe` also runs the tests at the bottom of this file.

use std::ptr;

fn sum_strided(values: &[u64], step: usize) -> u64 {
    assert!(step > 0);
    let p = values.as_ptr();
    let mut total = 0;
    let mut i = 0;
    while i < values.len() {
        todo!();
        i += step;
    }
    total
}

fn reverse<T>(s: &mut [T]) {
    if s.len() < 2 {
        return;
    }
    let mut front: *mut T = s.as_mut_ptr();
    todo!()
}

fn index_of<T: PartialEq>(s: &[T], needle: &T) -> Option<usize> {
    todo!()
}

fn main() {
    let mut words = vec!["one".to_string(), "two".into(), "three".into()];
    reverse(&mut words);
    println!("{words:?} {:?}", index_of(&words, &"two".to_string()));
    println!("{}", sum_strided(&[1, 2, 3, 4, 5], 2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strided() {
        let v: Vec<u64> = (1..=10).collect();
        assert_eq!(sum_strided(&v, 1), 55);
        assert_eq!(sum_strided(&v, 3), 1 + 4 + 7 + 10);
        assert_eq!(sum_strided(&v, 100), 1);
        assert_eq!(sum_strided(&[], 2), 0);
    }

    #[test]
    fn reverses() {
        for n in 0..8 {
            let mut v: Vec<String> = (0..n).map(|i| i.to_string()).collect();
            let mut expected = v.clone();
            expected.reverse();
            reverse(&mut v);
            assert_eq!(v, expected);
        }
    }

    #[test]
    fn finds() {
        let v = ["a", "b", "c", "b"];
        assert_eq!(index_of(&v, &"a"), Some(0));
        assert_eq!(index_of(&v, &"b"), Some(1));
        assert_eq!(index_of(&v, &"z"), None);
        assert_eq!(index_of::<u8>(&[], &0), None);
    }
}
