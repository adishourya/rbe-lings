// GOAL
//   Practise finding bugs in unsafe code with drop-tracking tests: a leak, a double drop after a
//   panic, and an overlapping `copy_nonoverlapping` that tests can't see but Miri (and std's debug
//   precondition checks) can.
//
//   `retain_raw` is a hand-written `Vec::retain`: it keeps the elements for which `keep` returns
//   true, in order, compacting them to the front with raw pointer moves. It has THREE bugs.
//   The tests record the id of every dropped `Tracked` value, so they catch two of them:
//     - a value that is never dropped (leak),
//     - a value dropped twice when `keep` panics halfway (the `Vec` is in a broken state while
//       the closure runs, and unwinding drops it).
//   The third bug is undefined behaviour that "works" on every real CPU, so no assertion can see
//   it. In debug builds the standard library checks some `unsafe` preconditions and ABORTS the
//   whole test run on this one ("unsafe precondition(s) violated: ..."); in release builds
//   nothing would notice, while `cargo +nightly miri test` reports it either way. Find it by
//   reading the safety requirements of each `ptr` function used.
//
// DO
//   1. Fix all three bugs. Keep the raw-pointer approach (don't call `Vec::retain`).
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   ["apple", "kiwi", "banana"]
//
// `rbe` also runs the tests at the bottom of this file.

use std::ptr;

fn retain_raw<T>(v: &mut Vec<T>, mut keep: impl FnMut(&T) -> bool) {
    let len = v.len();
    let p = v.as_mut_ptr();
    let mut kept = 0;
    for i in 0..len {
        // SAFETY: `i < len`, and slots `i..len` haven't been touched yet.
        unsafe {
            let cur = p.add(i);
            if keep(&*cur) {
                // Move the element down to the next free slot.
                ptr::copy_nonoverlapping(cur, p.add(kept), 1);
                kept += 1;
            } else {
                // This element is removed.
                std::mem::forget(cur.read());
            }
        }
    }
    // SAFETY: slots `0..kept` now hold the kept elements.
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
