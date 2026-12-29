// GOAL
//   Practise declaring const parameters, building `[T; N]` for a non-`Copy` `T` with
//   `array::from_fn`, and giving the compiler a const argument it can't infer.
//
//   A fixed-capacity ring buffer: it keeps the last CAP values pushed, with no heap allocation for
//   the slots. The logic is done; it just doesn't compile.
//
// DO
//   1. The struct's parameter list is wrong: `CAP` is meant to be a value, not a type.
//   2. `[None; CAP]` needs `Option<T>: Copy`. Build the array another way.
//   3. In `main`, nothing tells the compiler what `CAP` is. Say it's 3.
//
// RULES
//   - Leave the tests as they are. In `main`, change only what the steps say.
//
// PRINTS, when it's right
//   last 3: ["beta", "gamma", "delta"]
//
// `rbe` also runs the tests at the bottom of this file.

struct Ring<T, CAP: usize> {
    slots: [Option<T>; CAP],
    next: usize, // where the next push goes
    len: usize,
}

impl<T, const CAP: usize> Ring<T, CAP> {
    fn new() -> Self {
        Ring {
            slots: [None; CAP],
            next: 0,
            len: 0,
        }
    }

    fn capacity(&self) -> usize {
        CAP
    }

    // Overwrites the oldest value once full, and returns it.
    fn push(&mut self, value: T) -> Option<T> {
        let old = self.slots[self.next].replace(value);
        self.next = (self.next + 1) % CAP;
        self.len = (self.len + 1).min(CAP);
        old
    }

    // Oldest first.
    fn iter(&self) -> impl Iterator<Item = &T> {
        let start = (self.next + CAP - self.len) % CAP;
        (0..self.len).filter_map(move |i| self.slots[(start + i) % CAP].as_ref())
    }
}

fn main() {
    let mut recent = Ring::new();
    for word in ["alpha", "beta", "gamma", "delta"] {
        recent.push(word.to_string());
    }
    let words: Vec<&String> = recent.iter().collect();
    println!("last {}: {words:?}", recent.capacity());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_last_cap_values() {
        let mut r: Ring<String, 2> = Ring::new();
        assert_eq!(r.iter().count(), 0);
        assert_eq!(r.push("a".into()), None);
        assert_eq!(r.push("b".into()), None);
        assert_eq!(r.push("c".into()), Some("a".to_string()));
        let v: Vec<&str> = r.iter().map(|s| s.as_str()).collect();
        assert_eq!(v, ["b", "c"]);
    }

    #[test]
    fn capacity_is_in_the_type() {
        let r = Ring::<Vec<u8>, 5>::new();
        assert_eq!(r.capacity(), 5);
        // No heap: the slots live inline, CAP of them.
        assert!(std::mem::size_of::<Ring<Box<u8>, 5>>() >= 5 * std::mem::size_of::<Box<u8>>());
    }
}
