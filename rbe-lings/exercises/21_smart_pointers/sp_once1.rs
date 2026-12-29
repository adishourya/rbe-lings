// GOAL
//   Practise `OnceCell` for a lazily computed field behind `&self`, `LazyLock` for a `static` that
//   needs a non-const initialiser, and `OnceLock::set` for a global decided at runtime.
//
// DO
//   1. `static PRIMES` doesn't compile: "cannot call non-const fn `primes_below` in statics". Make
//      it a `LazyLock` so the table is built on first use. `nth_prime` can stay as is.
//   2. Fill in `Catalog::position`: build the name -> index map in `index` the first time it's
//      needed (count each build in `builds`), and look the name up in it.
//   3. Fill in `set_motto` and `motto`, using the `MOTTO` static.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   Some(2) Some(541) Some(1)
//   motto: measure twice
//
// `rbe` also runs the tests at the bottom of this file.

use std::cell::{Cell, OnceCell};
use std::collections::HashMap;
use std::sync::{LazyLock, OnceLock};

fn primes_below(limit: u32) -> Vec<u32> {
    (2..limit)
        .filter(|n| (2..*n).take_while(|d| d * d <= *n).all(|d| n % d != 0))
        .collect()
}

static PRIMES: Vec<u32> = primes_below(10_000);

fn nth_prime(n: usize) -> Option<u32> {
    PRIMES.get(n).copied()
}

struct Catalog {
    items: Vec<String>,
    index: OnceCell<HashMap<String, usize>>,
    builds: Cell<u32>,
}

impl Catalog {
    fn new(items: &[&str]) -> Self {
        Catalog {
            items: items.iter().map(|s| s.to_string()).collect(),
            index: OnceCell::new(),
            builds: Cell::new(0),
        }
    }

    fn position(&self, name: &str) -> Option<usize> {
        todo!()
    }
}

static MOTTO: OnceLock<String> = OnceLock::new();

// Sets the motto. Only the first call wins; later calls return `Err` with the rejected motto.
fn set_motto(motto: &str) -> Result<(), String> {
    todo!()
}

// The motto, or "(none)" if it was never set.
fn motto() -> &'static str {
    todo!()
}

fn main() {
    set_motto("measure twice").unwrap();
    let c = Catalog::new(&["bolt", "nut", "washer"]);
    println!(
        "{:?} {:?} {:?}",
        nth_prime(0),
        nth_prime(99),
        c.position("nut")
    );
    println!("motto: {}", motto());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn primes() {
        assert_eq!(nth_prime(0), Some(2));
        assert_eq!(nth_prime(4), Some(11));
        assert_eq!(nth_prime(1228), Some(9973));
        assert_eq!(nth_prime(1229), None);
    }

    #[test]
    fn catalog_builds_once() {
        let c = Catalog::new(&["a", "b", "c"]);
        assert_eq!(c.builds.get(), 0);
        assert_eq!(c.position("c"), Some(2));
        assert_eq!(c.position("a"), Some(0));
        assert_eq!(c.position("zzz"), None);
        assert_eq!(c.builds.get(), 1);
        assert_eq!(c.index.get().map(|m| m.len()), Some(3));
    }

    #[test]
    fn motto_once() {
        // The only test that touches the global, so test order doesn't matter.
        assert_eq!(motto(), "(none)");
        assert_eq!(set_motto("first"), Ok(()));
        assert_eq!(set_motto("second"), Err("second".to_string()));
        assert_eq!(motto(), "first");
    }
}
