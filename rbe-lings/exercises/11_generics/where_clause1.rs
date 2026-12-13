// Practises: `where` clauses: bounds written after the signature, and bounds on types other than
// a bare type parameter, such as `Option<T>: Debug`.
// RBE: Generics → Where clauses

use std::fmt::{Debug, Display};

trait DebugInOption {
    fn debug_in_option(self) -> String;
}

// TODO (1): doesn't compile: `Option<T>` doesn't implement `Debug`. The body formats
// `Some(self)`, so the bound it needs is on `Option<T>`, not on `T`. Say exactly that with a
// `where` clause between `for T` and `{`.
impl<T> DebugInOption for T {
    fn debug_in_option(self) -> String {
        format!("{:?}", Some(self))
    }
}

// TODO (2): this compiles, but the signature is hard to read. Move both sets of bounds into a
// `where` clause, so that the `<...>` only lists the names `K, V`.
fn entry<K: Display + PartialOrd + Copy, V: Debug + Clone>(key: K, limit: K, value: &V) -> String {
    if key > limit {
        format!("{key}: (too big)")
    } else {
        format!("{key}: {:?}", value.clone())
    }
}

fn main() {
    println!("{}", vec![1, 2, 3].debug_in_option());
    println!("{}", entry(3, 10, &"three"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_option() {
        assert_eq!(vec![1, 2, 3].debug_in_option(), "Some([1, 2, 3])");
        assert_eq!("hi".debug_in_option(), "Some(\"hi\")");
        assert_eq!(Some(5).debug_in_option(), "Some(Some(5))");
    }

    #[test]
    fn entries() {
        assert_eq!(entry(3, 10, &"three"), "3: \"three\"");
        assert_eq!(entry(30, 10, &vec!['x']), "30: (too big)");
    }
}
