use std::ops::{Deref, DerefMut};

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

    // Associated functions rather than methods: a method `is_dirty(&self)` would shadow any
    // `is_dirty` method the wrapped `T` happens to have.
    fn is_dirty(this: &Self) -> bool {
        this.dirty
    }

    fn mark_clean(this: &mut Self) {
        this.dirty = false;
    }
}

impl<T> Deref for Tracked<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.value
    }
}

impl<T> DerefMut for Tracked<T> {
    // Every `&mut` path into the value goes through here (assignments, `&mut self` methods,
    // coercion to `&mut Target`), so this is the one place that needs to set the flag. It's
    // conservative: handing out a `&mut` counts as a write even if nobody writes through it.
    fn deref_mut(&mut self) -> &mut T {
        self.dirty = true;
        &mut self.value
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
