// Practises: `use` lines, and `::` (paths: modules, types, enum variants) versus `.` (values).
// Python: `from collections import Counter`, and `.` for everything.
// Lesson: Start here → Paths, `::` and `use`. RBE: Modules → The `use` declaration.
//
// This file doesn't compile. Fix the errors one at a time, top to bottom.

// TODO: `HashMap` lives in `std::collections`, not `std`. Fix the path.
use std::HashMap;
// TODO: import the `fmt` *module* so that `fmt::Display` below works.
use std::fmt::Display;

#[derive(Debug, PartialEq)]
enum Light {
    Red,
    Green,
}

mod shapes {
    pub fn square(x: u32) -> u32 {
        x * x
    }
}

struct Name(String);

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "<{}>", self.0)
    }
}

fn word_lengths(words: &[&str]) -> HashMap<String, usize> {
    // TODO: `new` is an associated function of the type: `Type::new()`.
    let mut map = HashMap.new();
    for w in words {
        // TODO: `len` is a method on the value `w`, so it needs `.`.
        map.insert(w.to_string(), w::len());
    }
    map
}

fn next(light: Light) -> Light {
    match light {
        // TODO: enum variants are reached with `::` too.
        Light.Red => Light.Green,
        Light.Green => Light.Red,
    }
}

fn area() -> u32 {
    // TODO: `square` is inside the module `shapes`.
    shapes.square(4)
}

fn main() {
    println!("{:?}", word_lengths(&["hi", "there"]));
    println!("{:?} {} {}", next(Light::Red), area(), Name("ann".into()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lengths() {
        let m = word_lengths(&["hi", "there"]);
        assert_eq!(m["hi"], 2);
        assert_eq!(m["there"], 5);
    }

    #[test]
    fn lights() {
        assert_eq!(next(Light::Red), Light::Green);
        assert_eq!(next(Light::Green), Light::Red);
    }

    #[test]
    fn squares_and_names() {
        assert_eq!(area(), 16);
        assert_eq!(Name("ann".into()).to_string(), "<ann>");
    }
}
