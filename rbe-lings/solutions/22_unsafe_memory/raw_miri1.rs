use std::ptr;

fn retain_raw<T>(v: &mut Vec<T>, mut keep: impl FnMut(&T) -> bool) {
    let len = v.len();
    // Bug 2 (double drop): while we work, slots hold moved-out or duplicated values. If `keep`
    // panics, unwinding drops `v` with its old `len`, dropping those again. With `len = 0`
    // for the duration, a panic merely leaks the elements, which is safe.
    // SAFETY: 0 <= capacity, and there are no elements to initialise.
    unsafe { v.set_len(0) };
    let p = v.as_mut_ptr();
    let mut kept = 0;
    for i in 0..len {
        // SAFETY: `kept <= i < len`. Slots `i..len` still hold the original, untouched elements,
        // and slots `0..kept` hold the kept ones, so `cur` is initialised and `p.add(kept)` is a
        // slot whose value has already been moved out or dropped.
        unsafe {
            let cur = p.add(i);
            if keep(&*cur) {
                // Bug 3 (UB that Miri and debug-build precondition checks see): when `kept == i` the source and destination
                // are the same slot, and `copy_nonoverlapping` requires them not to overlap.
                // Skip the no-op move (`ptr::copy` would also be correct).
                if kept != i {
                    ptr::copy_nonoverlapping(cur, p.add(kept), 1);
                }
                kept += 1;
            } else {
                // Bug 1 (leak): `forget` never runs the destructor. Drop it in place; its slot
                // is then free for a later kept element to move into.
                ptr::drop_in_place(cur);
            }
        }
    }
    // SAFETY: slots `0..kept` now hold the kept elements, each exactly once.
    unsafe { v.set_len(kept) };
}

fn main() {
    let mut v: Vec<String> = ["apple", "kiwi", "banana", "fig"]
        .map(String::from)
        .to_vec();
    retain_raw(&mut v, |s| s.len() > 3);
    println!("{v:?}");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::panic::{AssertUnwindSafe, catch_unwind};

    thread_local! {
        static DROPPED: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
    }

    fn take_dropped() -> Vec<u32> {
        let mut ids = DROPPED.with(|d| std::mem::take(&mut *d.borrow_mut()));
        ids.sort();
        ids
    }

    // Records its id when dropped. Plain data inside, so even a double drop stays observable
    // (it's still a bug, and UB for types that own memory).
    #[derive(Debug)]
    struct Tracked(u32);

    impl Drop for Tracked {
        fn drop(&mut self) {
            DROPPED.with(|d| d.borrow_mut().push(self.0));
        }
    }

    fn tracked(n: u32) -> Vec<Tracked> {
        (0..n).map(Tracked).collect()
    }

    #[test]
    fn keeps_the_right_ones() {
        let mut v: Vec<i32> = (1..=10).collect();
        retain_raw(&mut v, |x| x % 3 != 0);
        assert_eq!(v, [1, 2, 4, 5, 7, 8, 10]);
        let mut words: Vec<String> = ["a", "bb", "ccc", "dd"].map(String::from).to_vec();
        retain_raw(&mut words, |w| w.len() == 2);
        assert_eq!(words, ["bb", "dd"]);
        let mut empty: Vec<String> = vec![];
        retain_raw(&mut empty, |_| true);
        assert!(empty.is_empty());
    }

    #[test]
    fn removed_values_are_dropped_immediately() {
        take_dropped();
        let mut v = tracked(8);
        retain_raw(&mut v, |t| t.0 % 2 == 0);
        assert_eq!(take_dropped(), [1, 3, 5, 7]);
        let ids: Vec<u32> = v.iter().map(|t| t.0).collect();
        assert_eq!(ids, [0, 2, 4, 6]);
        drop(v);
        assert_eq!(take_dropped(), [0, 2, 4, 6]);
    }

    #[test]
    fn panic_in_keep_never_drops_twice() {
        take_dropped();
        let mut v = tracked(6);
        let r = catch_unwind(AssertUnwindSafe(|| {
            retain_raw(&mut v, |t| {
                if t.0 == 4 {
                    panic!("expected panic: `keep` fails on element 4");
                }
                t.0 % 2 == 0
            });
        }));
        assert!(r.is_err());
        drop(v);
        let ids = take_dropped();
        let mut unique = ids.clone();
        unique.dedup();
        assert_eq!(ids, unique, "some value was dropped twice: {ids:?}");
        // Leaking the not-yet-processed elements after a panic is acceptable (it's safe);
        // dropping the removed ones (1 and 3) is still required.
        assert!(ids.contains(&1) && ids.contains(&3));
    }
}
