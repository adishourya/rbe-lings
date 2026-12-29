// Practises: implementing traits for types with a lifetime parameter: the `impl` declares the
// lifetime too, `impl<'a> Trait for Type<'a>` (or uses `'_` when it doesn't need a name).
// RBE: Scoping rules → Lifetimes → Traits

use std::fmt;

#[derive(Debug)]
struct Borrowed<'a> {
    x: &'a i32,
}

// TODO (1): implement `Default` for `Borrowed`, with `x` pointing at the number 10.
// (`&10` is fine: a reference to a constant expression lives for the whole program.)

struct Labelled<'a> {
    label: &'a str,
    value: &'a i32,
}

// TODO (2): implement `fmt::Display` for `Labelled` so it prints "label = value", e.g. "x = 3".

fn main() {
    let b: Borrowed = Default::default();
    println!("b is {b:?}");
    let n = 3;
    let l = Labelled {
        label: "x",
        value: &n,
    };
    println!("{l}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default() {
        let b = Borrowed::default();
        assert_eq!(*b.x, 10);
    }

    #[test]
    fn display() {
        let label = String::from("answer");
        let n = 42;
        let l = Labelled {
            label: &label,
            value: &n,
        };
        assert_eq!(l.to_string(), "answer = 42");
    }
}
