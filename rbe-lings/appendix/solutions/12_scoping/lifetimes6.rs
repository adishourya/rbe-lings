use std::fmt;

#[derive(Debug)]
struct Borrowed<'a> {
    x: &'a i32,
}

// Written out, this is `impl<'a> Default for Borrowed<'a>`. The body never names the lifetime,
// so `'_` is enough. `&10` is a `&'static i32`, which coerces to any shorter `'a`.
impl Default for Borrowed<'_> {
    fn default() -> Self {
        Borrowed { x: &10 }
    }
}

struct Labelled<'a> {
    label: &'a str,
    value: &'a i32,
}

impl fmt::Display for Labelled<'_> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} = {}", self.label, self.value)
    }
}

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
