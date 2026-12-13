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
        // The `Ref` lives only for this statement: `.copied()` gets the number out, then the
        // guard is dropped before we recurse. Holding a `RefMut` across `self.fib(..)` (as
        // before) means the inner call's `borrow_mut` finds the cell already borrowed.
        let hit = self.cache.borrow().get(&n).copied();
        if let Some(v) = hit {
            return v;
        }
        self.misses.set(self.misses.get() + 1);
        let v = self.fib(n - 1) + self.fib(n - 2);
        // A fresh, short `borrow_mut`, once no other borrow is alive.
        self.cache.borrow_mut().insert(n, v);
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
        // Readers share; a writer excludes everyone; a dropped guard frees the cell.
        assert_eq!(probe(), [true, false, false, true]);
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
