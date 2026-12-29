// GOAL
//   Practise `RefCell` borrow tracking at runtime: `borrow`/`borrow_mut` guards, when they are
//   released, the `BorrowMutError` panic, and `try_borrow*` to ask without panicking.
//
// DO
//   1. Predict `probe`: which of the four `try_borrow*` calls succeed? Replace the `[false; 4]` in
//      the test `probe_borrows`.
//   2. `Memo::fib` panics with "already borrowed: BorrowMutError" (run the tests to see). Find the
//      guard that is alive for too long and restructure `fib` so it never holds a borrow of
//      `cache` across the recursive calls. Keep `fib(&self, ...)`.
//
// RULES
//   - Leave `main` as it is. In the tests, change only what the steps say.
//
// PRINTS
//   First what `probe` returns, which isn't shown here because it's the answer to step 1. Then:
//   fib(80) = 23416728348467685 (79 misses)
//
// `rbe` also runs the tests at the bottom of this file.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

fn probe() -> [bool; 4] {
    let c = RefCell::new(5);
    let r = c.borrow();
    let a = c.try_borrow().is_ok();
    let b = c.try_borrow_mut().is_ok();
    drop(r);
    let m = c.borrow_mut();
    let d = c.try_borrow().is_ok();
    drop(m);
    let e = c.try_borrow_mut().is_ok();
    [a, b, d, e]
}

// Fibonacci with a cache that fills itself in behind `&self`.
struct Memo {
    cache: RefCell<HashMap<u64, u64>>,
    misses: Cell<u32>,
}

impl Memo {
    fn new() -> Self {
        Memo {
            cache: RefCell::new(HashMap::new()),
            misses: Cell::new(0),
        }
    }

    fn fib(&self, n: u64) -> u64 {
        if n < 2 {
            return n;
        }
        let mut cache = self.cache.borrow_mut();
        if let Some(&v) = cache.get(&n) {
            return v;
        }
        self.misses.set(self.misses.get() + 1);
        let v = self.fib(n - 1) + self.fib(n - 2);
        cache.insert(n, v);
        v
    }
}

fn main() {
    println!("{:?}", probe());
    let m = Memo::new();
    println!("fib(80) = {} ({} misses)", m.fib(80), m.misses.get());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_borrows() {
        assert_eq!(probe(), [false; 4]);
    }

    #[test]
    fn fib_values() {
        let m = Memo::new();
        assert_eq!(m.fib(0), 0);
        assert_eq!(m.fib(1), 1);
        assert_eq!(m.fib(10), 55);
        assert_eq!(m.fib(90), 2_880_067_194_370_816_120);
    }

    #[test]
    fn each_value_computed_once() {
        let m = Memo::new();
        m.fib(30);
        // 2..=30 each missed exactly once.
        assert_eq!(m.misses.get(), 29);
        m.fib(30);
        m.fib(20);
        assert_eq!(m.misses.get(), 29);
        assert_eq!(m.cache.borrow().len(), 29);
    }
}
