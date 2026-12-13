use std::cell::{Cell, OnceCell};
use std::collections::HashMap;
use std::sync::{LazyLock, OnceLock};

fn primes_below(limit: u32) -> Vec<u32> {
    (2..limit)
        .filter(|n| (2..*n).take_while(|d| d * d <= *n).all(|d| n % d != 0))
        .collect()
}

// A `static` initialiser must be a constant expression; `LazyLock` stores the (constant)
// function pointer instead and runs it on first deref, from whichever thread gets there first.
static PRIMES: LazyLock<Vec<u32>> = LazyLock::new(|| primes_below(10_000));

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
        // `get_or_init` hands back a plain `&HashMap` (no guard): once full, the cell can never
        // be overwritten through `&self`, so the reference can't dangle.
        let index = self.index.get_or_init(|| {
            self.builds.set(self.builds.get() + 1);
            self.items
                .iter()
                .enumerate()
                .map(|(i, s)| (s.clone(), i))
                .collect()
        });
        index.get(name).copied()
    }
}

static MOTTO: OnceLock<String> = OnceLock::new();

fn set_motto(motto: &str) -> Result<(), String> {
    // `set` on a full lock gives the value back in `Err`, so nothing is silently overwritten.
    MOTTO.set(motto.to_string())
}

fn motto() -> &'static str {
    // A `&'static OnceLock` lends out `&'static String`s: the value lives as long as the static.
    MOTTO.get().map_or("(none)", |s| s.as_str())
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
