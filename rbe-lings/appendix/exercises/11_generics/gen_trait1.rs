// Practises: a trait with a type parameter (`trait Name<T>`), implemented several times for one
// type, once per `T`; and a blanket `impl<T, U> Trait<T> for U`.
// RBE: Generics → Traits

// "Something that can absorb a `T`". The trait is generic over what gets absorbed.
trait Absorb<T> {
    fn absorb(&mut self, other: T);
}

// A `Vec<String>` can absorb a `&str`...
impl Absorb<&str> for Vec<String> {
    fn absorb(&mut self, other: &str) {
        self.push(other.to_string());
    }
}

// ...and a `char`, as a one-character string...
impl Absorb<char> for Vec<String> {
    fn absorb(&mut self, other: char) {
        // TODO (1)
        todo!()
    }
}

// TODO (2): ...and a whole `Vec<String>`, by appending all of its items (`Vec::extend` does that).
// Write this `impl` yourself; the tests won't compile without it.

// Like `DoubleDrop` on the RBE page: one blanket impl gives *every* type `U` a `pair_with`
// method for *every* `T`.
trait PairWith<T> {
    fn pair_with(self, other: T) -> (Self, T)
    where
        Self: Sized;
}

impl<T, U> PairWith<T> for U {
    fn pair_with(self, other: T) -> (U, T) {
        (self, other)
    }
}

fn main() {
    let mut log: Vec<String> = Vec::new();
    log.absorb("start");
    log.absorb('!');
    println!("{log:?} {:?}", 1.pair_with("one"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absorbs_everything() {
        let mut v: Vec<String> = Vec::new();
        // Which `absorb` runs is decided by the argument's type.
        v.absorb("a");
        v.absorb('b');
        v.absorb(vec!["c".to_string(), "d".to_string()]);
        assert_eq!(v, ["a", "b", "c", "d"]);
    }

    #[test]
    fn blanket() {
        assert_eq!('x'.pair_with(2.5), ('x', 2.5));
        assert_eq!("k".pair_with(vec![1]), ("k", vec![1]));
    }
}
