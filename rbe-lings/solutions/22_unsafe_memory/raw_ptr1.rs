use std::ptr;

fn sum_strided(values: &[u64], step: usize) -> u64 {
    assert!(step > 0);
    let p = values.as_ptr();
    let mut total = 0;
    let mut i = 0;
    while i < values.len() {
        // SAFETY: `i < len`, so `p.add(i)` points at an element of `values`, which is borrowed
        // (alive, not mutated) for the whole function.
        total += unsafe { *p.add(i) };
        i += step;
    }
    total
}

fn reverse<T>(s: &mut [T]) {
    if s.len() < 2 {
        return;
    }
    let mut front: *mut T = s.as_mut_ptr();
    // SAFETY: `len >= 2`, so `len - 1` is the last element, inside the allocation. Both pointers
    // come from the same `as_mut_ptr` call, so they share its provenance.
    let mut back: *mut T = unsafe { front.add(s.len() - 1) };
    while front < back {
        // SAFETY: `front <= back` are both in bounds and point at initialised `T`s. `ptr::swap`
        // swaps the bytes; no value is duplicated or dropped. Stepping inwards keeps them in
        // bounds: we stop as soon as they meet or cross.
        unsafe {
            ptr::swap(front, back);
            front = front.add(1);
            back = back.sub(1);
        }
    }
}

fn index_of<T: PartialEq>(s: &[T], needle: &T) -> Option<usize> {
    let start = s.as_ptr();
    // SAFETY: one past the end is a valid pointer to compute (just not to dereference).
    let end = unsafe { start.add(s.len()) };
    let mut p = start;
    while p != end {
        // SAFETY: `start <= p < end`, so `p` points at a live element of `s`.
        if unsafe { &*p } == needle {
            // SAFETY: both pointers are derived from `start`, in the same allocation, and the
            // distance is a whole number of `T`s.
            return Some(unsafe { p.offset_from(start) } as usize);
        }
        // SAFETY: `p < end`, so `p + 1 <= end`: still in bounds or one past the end.
        p = unsafe { p.add(1) };
    }
    None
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
