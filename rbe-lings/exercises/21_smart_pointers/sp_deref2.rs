// GOAL
//   Practise `DerefMut` (assigning and calling `&mut self` methods through a smart pointer), and
//   using it as a hook: the pointer notices every mutable access.
//
//   `Tracked<T>` wraps a value and remembers whether anyone has had mutable access to it, like a
//   "dirty" flag that tells an editor whether to save.
//
// DO
//   1. `bump_retries` and `rename` don't compile: "cannot assign to data in dereference of
//      `Tracked<Config>`". Implement `DerefMut` for `Tracked<T>` so that it sets `dirty`.
//   2. `Tracked::is_dirty` and `Tracked::mark_clean` are associated functions, not methods
//      (`Tracked::is_dirty(&t)`, like `Rc::strong_count`). Fill them in.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   dev dirty=false
//   dev retries=4 dirty=true
//
// `rbe` also runs the tests at the bottom of this file.

use std::ops::Deref;

#[derive(Debug, Clone, PartialEq)]
struct Config {
    name: String,
    retries: u32,
}

struct Tracked<T> {
    value: T,
    dirty: bool,
}

impl<T> Tracked<T> {
    fn new(value: T) -> Self {
        Tracked {
            value,
            dirty: false,
        }
    }

    fn is_dirty(this: &Self) -> bool {
        todo!()
    }

    fn mark_clean(this: &mut Self) {
        todo!()
    }
}

impl<T> Deref for Tracked<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.value
    }
}

fn bump_retries(cfg: &mut Tracked<Config>) {
    cfg.retries += 1;
}

fn rename(cfg: &mut Tracked<Config>, name: &str) {
    cfg.name.clear();
    cfg.name.push_str(name);
}

fn main() {
    let mut cfg = Tracked::new(Config {
        name: "dev".into(),
        retries: 3,
    });
    println!("{} dirty={}", cfg.name, Tracked::is_dirty(&cfg));
    bump_retries(&mut cfg);
    println!(
        "{} retries={} dirty={}",
        cfg.name,
        cfg.retries,
        Tracked::is_dirty(&cfg)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reading_keeps_it_clean() {
        let cfg = Tracked::new(Config {
            name: "a".into(),
            retries: 0,
        });
        assert_eq!(cfg.name.len(), 1);
        assert_eq!(
            *cfg,
            Config {
                name: "a".into(),
                retries: 0
            }
        );
        assert!(!Tracked::is_dirty(&cfg));
    }

    #[test]
    fn writing_makes_it_dirty() {
        let mut cfg = Tracked::new(Config {
            name: "a".into(),
            retries: 0,
        });
        bump_retries(&mut cfg);
        assert_eq!(cfg.retries, 1);
        assert!(Tracked::is_dirty(&cfg));
        Tracked::mark_clean(&mut cfg);
        assert!(!Tracked::is_dirty(&cfg));
        rename(&mut cfg, "prod");
        assert_eq!(cfg.name, "prod");
        assert!(Tracked::is_dirty(&cfg));
    }

    #[test]
    fn coercion_to_mut_slice() {
        // `&mut Tracked<Vec<i32>>` -> `&mut Vec<i32>` -> `&mut [i32]`: needs `DerefMut`.
        let mut v = Tracked::new(vec![3, 1, 2]);
        let s: &mut [i32] = &mut v;
        s.sort();
        assert_eq!(*v, [1, 2, 3]);
        assert!(Tracked::is_dirty(&v));
    }
}
