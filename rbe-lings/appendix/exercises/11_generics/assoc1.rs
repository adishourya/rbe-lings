// Practises: associated types (`type A;` inside a trait) instead of extra type parameters, so
// code using the trait doesn't have to name them.
// RBE: Generics → Associated items → The Problem, Associated types
//
// This is the `Contains` trait from "The Problem", halfway through being converted to associated
// types. Before, it was `trait Contains<A, B>`, and every user had to repeat `A` and `B`:
//     fn difference<A, B, C>(container: &C) -> i32 where C: Contains<A, B> { ... }
// Now `difference` below is just `fn difference<C: Contains>`.

trait Contains {
    // TODO (1): declare the two associated types `A` and `B` that the methods refer to.

    fn contains(&self, a: &Self::A, b: &Self::B) -> bool;
    fn first(&self) -> i32;
    fn last(&self) -> i32;
}

struct Container(i32, i32);

impl Contains for Container {
    // TODO (2): say what `A` and `B` are for a `Container`.

    fn contains(&self, a: &i32, b: &i32) -> bool {
        &self.0 == a && &self.1 == b
    }
    fn first(&self) -> i32 {
        self.0
    }
    fn last(&self) -> i32 {
        self.1
    }
}

// A labelled jar holding a number of sweets.
struct Jar {
    label: String,
    count: i32,
}

impl Contains for Jar {
    // TODO (3): a `Jar` contains a `String` label and an `i32` count. Fill in the types here and
    // in `contains`'s parameters (where the `_` placeholders are).

    fn contains(&self, label: &_, count: &_) -> bool {
        &self.label == label && &self.count == count
    }
    fn first(&self) -> i32 {
        0
    }
    fn last(&self) -> i32 {
        self.count
    }
}

fn difference<C: Contains>(container: &C) -> i32 {
    container.last() - container.first()
}

// `C::A` reads "the `A` that `C` picked".
fn contains_both<C: Contains>(container: &C, a: &C::A, b: &C::B) -> bool {
    // TODO (4)
    todo!()
}

fn main() {
    let c = Container(3, 10);
    println!("difference: {}", difference(&c));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn container() {
        let c = Container(3, 10);
        assert!(contains_both(&c, &3, &10));
        assert!(!contains_both(&c, &10, &3));
        assert_eq!(difference(&c), 7);
    }

    #[test]
    fn jar() {
        let j = Jar {
            label: "mints".to_string(),
            count: 12,
        };
        assert!(contains_both(&j, &"mints".to_string(), &12));
        assert!(!contains_both(&j, &"toffee".to_string(), &12));
        assert_eq!(difference(&j), 12);
    }
}
