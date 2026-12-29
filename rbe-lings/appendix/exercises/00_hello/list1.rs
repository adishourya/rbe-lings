// Practises: `write!` returns a `fmt::Result`; chaining several writes with `?`.
// RBE: Display → Testcase: List

use std::fmt;

struct List(Vec<i32>);

impl fmt::Display for List {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let vec = &self.0;

        write!(f, "[")?;
        // TODO: write each element as `index: value`, separated by ", ".
        // Example: List(vec![1, 2, 3]) -> "[0: 1, 1: 2, 2: 3]"
        // Hint: `vec.iter().enumerate()`, and use `?` after every `write!`.
        todo!();
        write!(f, "]")
    }
}

fn main() {
    println!("{}", List(vec![1, 2, 3]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three() {
        assert_eq!(List(vec![1, 2, 3]).to_string(), "[0: 1, 1: 2, 2: 3]");
    }

    #[test]
    fn empty() {
        assert_eq!(List(vec![]).to_string(), "[]");
    }
}
